//! Window procedure and pointer/laser-timer handling for `RecInkWin`.

use snaprkaps_record::{InkTool, INK_COLORS};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{repaint_current, INK, LASER_POLL_MS, LASER_TIMER};

fn pt_in(lparam: LPARAM) -> (f32, f32) {
    (
        i32::from((lparam.0 & 0xFFFF) as u16 as i16) as f32,
        i32::from(((lparam.0 >> 16) & 0xFFFF) as u16 as i16) as f32,
    )
}

pub(super) extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            // SAFETY: setting crosshair cursor while draw mode captures pointer.
            unsafe {
                if let Ok(c) = LoadCursorW(None, IDC_CROSS) {
                    let _ = SetCursor(Some(c));
                    return LRESULT(1);
                }
            }
        }
        WM_LBUTTONDOWN => {
            let (x, y) = pt_in(lparam);
            // SAFETY: capturing pointer for live stroke on our own window.
            unsafe { SetCapture(hwnd) };
            let start_timer = INK.with(|s| {
                let mut g = s.borrow_mut();
                let Some(st) = g.as_mut() else { return false };
                if !st.capture_input {
                    return false;
                }
                st.drawing = true;
                let now_ms = st.t0.elapsed().as_millis() as u64;
                let color = INK_COLORS[st.color_idx % INK_COLORS.len()];
                if let Ok(mut b) = st.board.lock() {
                    b.begin_stroke(st.tool, color, x, y, now_ms);
                }
                st.tool == InkTool::Laser
            });
            if start_timer {
                // SAFETY: starts 33 ms fade timer for active laser trail.
                unsafe { SetTimer(Some(hwnd), LASER_TIMER, LASER_POLL_MS, None) };
            }
            repaint_current();
        }
        WM_MOUSEMOVE => {
            let (x, y) = pt_in(lparam);
            let moved = INK.with(|s| {
                let g = s.borrow();
                let Some(st) = g.as_ref() else { return false };
                if !st.drawing {
                    return false;
                }
                let now_ms = st.t0.elapsed().as_millis() as u64;
                if let Ok(mut b) = st.board.lock() {
                    b.move_stroke(x, y, now_ms);
                }
                true
            });
            if moved {
                repaint_current();
            }
        }
        WM_LBUTTONUP => {
            // SAFETY: releasing mouse capture on our own window.
            let _ = unsafe { ReleaseCapture() };
            INK.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    st.drawing = false;
                    if let Ok(mut b) = st.board.lock() {
                        b.end_stroke();
                    }
                }
            });
            repaint_current();
        }
        WM_RBUTTONUP => {
            INK.with(|s| {
                if let Some(st) = s.borrow().as_ref() {
                    if let Ok(mut b) = st.board.lock() {
                        b.undo();
                    }
                }
            });
            repaint_current();
        }
        WM_TIMER if wparam.0 == LASER_TIMER => {
            let keep = INK.with(|s| {
                let g = s.borrow();
                let Some(st) = g.as_ref() else { return false };
                let now_ms = st.t0.elapsed().as_millis() as u64;
                st.board
                    .lock()
                    .map(|mut b| {
                        b.prune_laser(now_ms);
                        b.has_laser()
                    })
                    .unwrap_or(false)
            });
            if !keep {
                // SAFETY: stops fade timer once all laser trails expire.
                let _ = unsafe { KillTimer(Some(hwnd), LASER_TIMER) };
            }
            repaint_current();
        }
        // SAFETY: default window handling.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}
