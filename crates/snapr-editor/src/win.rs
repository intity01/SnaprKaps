//! The editor's Win32 window: creation, and a window procedure that turns messages into
//! egui events in a per-window inbox the editor drains every frame.

use std::cell::RefCell;
use std::collections::HashMap;

use egui::{Event, Modifiers, PointerButton, Pos2};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{ValidateRect, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
    VK_CONTROL, VK_MENU, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::keys;

/// What happened to a window since the last frame.
#[derive(Default)]
pub struct Inbox {
    pub events: Vec<Event>,
    pub resized: Option<(u32, u32)>,
    pub dpi: Option<u32>,
    pub close: bool,
    pub dirty: bool,
    pub focused: Option<bool>,
    /// Set by the editor after each frame; shown on WM_SETCURSOR.
    pub cursor: Option<PCWSTR>,
    tracking: bool,
    utf16: keys::Utf16,
}

thread_local! {
    static INBOXES: RefCell<HashMap<isize, Inbox>> = RefCell::new(HashMap::new());
}

pub fn with_inbox<R>(hwnd: HWND, f: impl FnOnce(&mut Inbox) -> R) -> R {
    INBOXES.with(|m| f(m.borrow_mut().entry(hwnd.0 as isize).or_default()))
}

pub fn forget(hwnd: HWND) {
    INBOXES.with(|m| m.borrow_mut().remove(&(hwnd.0 as isize)));
}

/// Not exported by the `windows` crate features we use.
const WM_MOUSELEAVE: u32 = 0x02A3;

const CLASS: PCWSTR = w!("snapr-editor");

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
    let mods = modifiers();
    let Some(key) = keys::key(wp.0 as u16) else {
        return;
    };
    let repeat = pressed && (lp.0 >> 30) & 1 == 1;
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
                let id = ib.cursor.unwrap_or(IDC_ARROW);
                // SAFETY: loading a system cursor by id and showing it.
                unsafe { SetCursor(LoadCursorW(None, id).ok()) };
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

/// The Win32 cursor for an egui cursor icon.
pub fn cursor(icon: egui::CursorIcon) -> PCWSTR {
    use egui::CursorIcon as C;
    match icon {
        C::Text => IDC_IBEAM,
        C::Crosshair => IDC_CROSS,
        C::PointingHand => IDC_HAND,
        C::Move | C::Grab | C::Grabbing | C::AllScroll => IDC_SIZEALL,
        C::NotAllowed | C::NoDrop => IDC_NO,
        C::Wait | C::Progress => IDC_WAIT,
        C::ResizeHorizontal | C::ResizeEast | C::ResizeWest | C::ResizeColumn => IDC_SIZEWE,
        C::ResizeVertical | C::ResizeNorth | C::ResizeSouth | C::ResizeRow => IDC_SIZENS,
        C::ResizeNeSw | C::ResizeNorthEast | C::ResizeSouthWest => IDC_SIZENESW,
        C::ResizeNwSe | C::ResizeNorthWest | C::ResizeSouthEast => IDC_SIZENWSE,
        _ => IDC_ARROW,
    }
}
