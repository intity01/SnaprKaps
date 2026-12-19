//! The editor's Win32 window: creation, and a window procedure that turns messages into
//! egui events in a per-window inbox the editor drains every frame.

use egui::{Event, Modifiers, PointerButton, Pos2};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ValidateRect, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::keys;
pub use crate::win_inbox::{forget, with_inbox, Inbox, RawKey};

/// Not exported by the `windows` crate features we use.
const WM_MOUSELEAVE: u32 = 0x02A3;

const CLASS: PCWSTR = w!("snaprkaps-editor");

/// Creates a hidden, resizable editor window with the given outer rectangle.
pub fn create(title: &str, outer: RECT) -> Result<HWND> {
    // SAFETY: registering a class with a static name and a valid window procedure; a second
    // registration fails harmlessly with "class already exists".
    let hinst = unsafe {
        let hinst = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            lpszClassName: CLASS,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            // Icon resource 1 of the executable (snaprkaps-app's build.rs); examples keep default.
            hIcon: LoadIconW(Some(hinst.into()), PCWSTR(std::ptr::without_provenance(1)))
                .unwrap_or_default(),
            hbrBackground: HBRUSH::default(),
            ..Default::default()
        };
        RegisterClassW(&class);
        hinst
    };
    let title: Vec<u16> = title.encode_utf16().chain([0]).collect();
    // SAFETY: the class is registered; `title` outlives the call.
    unsafe {
        CreateWindowExW(
            WS_EX_APPWINDOW,
            CLASS,
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW,
            outer.left,
            outer.top,
            outer.right - outer.left,
            outer.bottom - outer.top,
            None,
            None,
            Some(hinst.into()),
            None,
        )
    }
}

pub fn client_size(hwnd: HWND) -> (u32, u32) {
    let mut r = RECT::default();
    // SAFETY: `hwnd` is a live window; `r` is valid for the call.
    let _ = unsafe { GetClientRect(hwnd, &mut r) };
    (
        (r.right - r.left).max(1) as u32,
        (r.bottom - r.top).max(1) as u32,
    )
}

pub fn dpi(hwnd: HWND) -> u32 {
    // SAFETY: plain query on a live window.
    unsafe { GetDpiForWindow(hwnd) }.max(96)
}

fn modifiers() -> Modifiers {
    // SAFETY: plain state queries.
    let down = |vk: u16| unsafe { GetKeyState(vk as i32) } < 0;
    let ctrl = down(VK_CONTROL.0);
    Modifiers {
        alt: down(VK_MENU.0),
        ctrl,
        shift: down(VK_SHIFT.0),
        mac_cmd: false,
        command: ctrl,
    }
}

fn pos(hwnd: HWND, lp: LPARAM) -> Pos2 {
    let x = (lp.0 & 0xFFFF) as u16 as i16 as f32;
    let y = ((lp.0 >> 16) & 0xFFFF) as u16 as i16 as f32;
    let ppp = dpi(hwnd) as f32 / 96.0;
    Pos2::new(x / ppp, y / ppp)
}

/// Raises the smallest size in `info` to what the window asked for, as far as the screen goes.
fn keep_min(hwnd: HWND, min: egui::Vec2, info: &mut MINMAXINFO) {
    let (mut outer, inner) = (RECT::default(), client_size(hwnd));
    // SAFETY: `outer` is valid for the call.
    if unsafe { GetWindowRect(hwnd, &mut outer) }.is_err() {
        return;
    }
    let pixels = |points: f32| (points * dpi(hwnd) as f32 / 96.0).ceil() as i32;
    let wide = pixels(min.x) + (outer.right - outer.left - inner.0 as i32);
    let high = pixels(min.y) + (outer.bottom - outer.top - inner.1 as i32);
    let least = &mut info.ptMinTrackSize;
    least.x = least.x.max(wide.min(info.ptMaxSize.x));
    least.y = least.y.max(high.min(info.ptMaxSize.y));
}

/// Calls that can send messages back to this window procedure synchronously; they run
/// after the inbox borrow ends so the procedure is never re-entered while borrowed.
enum After {
    Nothing,
    Capture(bool),
    Move(RECT),
}

fn button(hwnd: HWND, lp: LPARAM, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: pos(hwnd, lp),
        button,
        pressed,
        modifiers: modifiers(),
    }
}

fn key_event(ib: &mut Inbox, wp: WPARAM, lp: LPARAM, pressed: bool) {
    let vk = wp.0 as u16;
    let mods = modifiers();
    let repeat = pressed && (lp.0 >> 30) & 1 == 1;
    let is_mod = matches!(vk, 0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5);
    if !is_mod && !repeat && (pressed || vk == 0x2C) {
        // SAFETY: plain GetKeyState query.
        let win = unsafe { GetKeyState(VK_LWIN.0 as i32) < 0 || GetKeyState(VK_RWIN.0 as i32) < 0 };
        ib.raw_keys.push(RawKey {
            vk,
            ctrl: mods.ctrl,
            alt: mods.alt,
            shift: mods.shift,
            win,
        });
    }
    let Some(key) = keys::key(vk) else {
        return;
    };
    if pressed && mods.command {
        match key {
            egui::Key::C => ib.events.push(Event::Copy),
            egui::Key::X => ib.events.push(Event::Cut),
            _ => {}
        }
    }
    ib.events.push(Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat,
        modifiers: mods,
    });
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_GETMINMAXINFO {
        if let Some(min) = with_inbox(hwnd, |ib| ib.min) {
            // SAFETY: for WM_GETMINMAXINFO, lParam points to a MINMAXINFO to be changed.
            keep_min(hwnd, min, unsafe { &mut *(lp.0 as *mut MINMAXINFO) });
            return LRESULT(0);
        }
    }
    let mut after = After::Nothing;
    let handled = with_inbox(hwnd, |ib| {
        ib.dirty = true;
        match msg {
            WM_MOUSEMOVE => {
                if !ib.tracking {
                    let mut t = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    // SAFETY: `t` is a valid, initialised struct for the call.
                    ib.tracking = unsafe { TrackMouseEvent(&mut t) }.is_ok();
                }
                ib.events.push(Event::PointerMoved(pos(hwnd, lp)));
            }
            WM_MOUSELEAVE => {
                ib.tracking = false;
                ib.events.push(Event::PointerGone);
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN
            | WM_MBUTTONUP => {
                let pressed = matches!(msg, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN);
                let b = match msg {
                    WM_LBUTTONDOWN | WM_LBUTTONUP => PointerButton::Primary,
                    WM_MBUTTONDOWN | WM_MBUTTONUP => PointerButton::Middle,
                    _ => PointerButton::Secondary,
                };
                ib.events.push(button(hwnd, lp, b, pressed));
                after = After::Capture(pressed);
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                let d = ((wp.0 >> 16) & 0xFFFF) as u16 as i16 as f32 / 120.0;
                let h = msg == WM_MOUSEHWHEEL;
                ib.events.push(Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: if h {
                        egui::vec2(d, 0.0)
                    } else {
                        egui::vec2(0.0, d)
                    },
                    modifiers: modifiers(),
                });
            }
            WM_KEYDOWN | WM_SYSKEYDOWN => key_event(ib, wp, lp, true),
            WM_KEYUP | WM_SYSKEYUP => key_event(ib, wp, lp, false),
            WM_CHAR => {
                if let Some(c) = ib.utf16.push(wp.0 as u16) {
                    ib.events.push(Event::Text(c.to_string()));
                }
            }
            WM_SIZE => ib.resized = Some(client_size(hwnd)),
            WM_DPICHANGED => {
                ib.dpi = Some(((wp.0 >> 16) & 0xFFFF) as u32);
                // SAFETY: for WM_DPICHANGED, lParam points to the suggested RECT.
                after = After::Move(unsafe { *(lp.0 as *const RECT) });
            }
            WM_SETFOCUS => ib.focused = Some(true),
            WM_KILLFOCUS => ib.focused = Some(false),
            WM_CLOSE => ib.close = true,
            WM_ERASEBKGND => return Some(LRESULT(1)),
            WM_PAINT => {
                // SAFETY: validating the whole client area of our window.
                let _ = unsafe { ValidateRect(Some(hwnd), None) };
                return Some(LRESULT(0));
            }
            WM_SETCURSOR if (lp.0 & 0xFFFF) as u32 == HTCLIENT => {
                let c = ib
                    .cursor
                    .or_else(|| crate::cursor::cursor(egui::CursorIcon::Default));
                // SAFETY: showing a live cursor handle.
                unsafe { SetCursor(c) };
                return Some(LRESULT(1));
            }
            _ => return None,
        }
        Some(LRESULT(0))
    });
    match after {
        After::Nothing => {}
        // SAFETY: capture for our own window, outside the inbox borrow.
        After::Capture(true) => unsafe {
            SetCapture(hwnd);
        },
        // SAFETY: releasing capture this thread set, outside the inbox borrow.
        After::Capture(false) => unsafe {
            let _ = ReleaseCapture();
        },
        // SAFETY: moving our own window to the system-suggested rect, outside the borrow.
        After::Move(r) => unsafe {
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let _ = SetWindowPos(
                hwnd,
                None,
                r.left,
                r.top,
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
        },
    }
    match handled {
        Some(r) if msg != WM_SIZE && msg != WM_SETFOCUS && msg != WM_KILLFOCUS => r,
        // SAFETY: default handling for everything we do not fully own.
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}
