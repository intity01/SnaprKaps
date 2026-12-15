//! The toast window's messages: drawing, hover, the close button and clicks.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{hide, with_state, FADE_TIMER, HIDE_TIMER, SHOW_MS, STATE};

const WM_MOUSELEAVE: u32 = 0x02A3;

/// Where the close button of this toast window is, and the window's scaling.
fn close_button(hwnd: HWND) -> (RECT, u32) {
    let mut client = RECT::default();
    // SAFETY: plain queries on our own window.
    let dpi = unsafe {
        let _ = GetClientRect(hwnd, &mut client);
        GetDpiForWindow(hwnd).max(96)
    };
    (crate::toast_close::rect(client.right, dpi), dpi)
}

fn pointer_in(lparam: LPARAM) -> POINT {
    POINT {
        x: i32::from((lparam.0 & 0xFFFF) as u16 as i16),
        y: i32::from(((lparam.0 >> 16) & 0xFFFF) as u16 as i16),
    }
}

/// Repaints only the button's corner, so the picture does not flicker.
fn repaint_button(hwnd: HWND) {
    let (button, _) = close_button(hwnd);
    // SAFETY: invalidating part of our own window; `button` lives for the call.
    let _ = unsafe { InvalidateRect(Some(hwnd), Some(&button), false) };
}

fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: BeginPaint/EndPaint pair on our own window.
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    STATE.with(|s| {
        if let Some(s) = s.borrow().as_ref() {
            if let Some(img) = &s.image {
                crate::toast_draw::paint(hwnd, hdc, img, s.saved.as_deref());
            } else if let Some((title, body)) = &s.notice {
                crate::toast_draw::paint_notice(hwnd, hdc, title, body);
            }
            if s.hover {
                let (button, dpi) = close_button(hwnd);
                crate::toast_close::paint(hdc, button, dpi, s.over_close);
            }
        }
    });
    // SAFETY: ends the paint begun above.
    let _ = unsafe { EndPaint(hwnd, &ps) };
}

pub(super) extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => paint(hwnd),
        // Never take focus, even when clicked.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            let over = crate::toast_close::contains(close_button(hwnd).0, pointer_in(lparam));
            let (mut start, mut changed) = (false, false);
            with_state(|s| {
                start = !s.hover;
                changed = start || s.over_close != over;
                s.hover = true;
                s.over_close = over;
                if s.fade.as_ref().is_some_and(|f| f.is_exiting()) {
                    if let Some(f) = s.fade.take() {
                        f.snap_opaque(hwnd, FADE_TIMER);
                    }
                }
            });
            if changed {
                repaint_button(hwnd);
            }
            if start {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: our own window and timer; `tme` is valid for the call.
                unsafe {
                    let _ = KillTimer(Some(hwnd), HIDE_TIMER);
                    let _ = TrackMouseEvent(&mut tme);
                }
            }
        }
        WM_MOUSELEAVE => {
            with_state(|s| {
                s.hover = false;
                s.over_close = false;
            });
            repaint_button(hwnd);
            // SAFETY: our own window's timer.
            unsafe { SetTimer(Some(hwnd), HIDE_TIMER, SHOW_MS, None) };
        }
        WM_TIMER if wparam.0 == HIDE_TIMER => {
            // SAFETY: stop auto-hide timer before starting exit fade.
            let _ = unsafe { KillTimer(Some(hwnd), HIDE_TIMER) };
            let next = crate::fade_win::WinFade::start_exit(
                hwnd,
                FADE_TIMER,
                90.0,
                crate::host::system_animations(),
            );
            if let Some(f) = next {
                with_state(|s| s.fade = Some(f));
            } else {
                hide(hwnd);
            }
        }
        WM_TIMER if wparam.0 == FADE_TIMER => {
            let mut finished_exit = false;
            with_state(|s| {
                if let Some(ref f) = s.fade {
                    if let Some(entering) = f.tick(hwnd, FADE_TIMER) {
                        s.fade = None;
                        finished_exit = !entering;
                    }
                }
            });
            if finished_exit {
                hide(hwnd);
            }
        }
        WM_LBUTTONUP => {
            let mut shown = false;
            with_state(|s| shown = s.hover);
            // Only a button the user can see closes; otherwise the click opens.
            if shown && crate::toast_close::contains(close_button(hwnd).0, pointer_in(lparam)) {
                hide(hwnd);
                return LRESULT(0);
            }
            let mut target = None;
            let (mut saved, mut open_file) = (None, false);
            with_state(|s| {
                s.fade = None;
                saved = s.saved.take();
                open_file = s.saved_opens_file;
                target = (s.image.is_some() && saved.is_none()).then_some((s.owner, s.clicked_msg));
            });
            if let Some(path) = saved {
                if open_file {
                    crate::reveal::open_path(&path);
                } else {
                    crate::reveal::in_explorer(&path);
                }
                with_state(|s| s.image = None);
            }
            crate::fade_win::cancel_timer_and_opaque(hwnd, FADE_TIMER);
            // SAFETY: our own window and timer.
            unsafe {
                let _ = KillTimer(Some(hwnd), HIDE_TIMER);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            if let Some((owner, m)) = target {
                // SAFETY: posting to our own main window.
                let _ = unsafe { PostMessageW(Some(owner), m, WPARAM(0), LPARAM(0)) };
            }
        }
        WM_RBUTTONUP => hide(hwnd),
        // SAFETY: default handling for everything else.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}
