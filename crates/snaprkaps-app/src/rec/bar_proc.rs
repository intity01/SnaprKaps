//! Window procedure, drag-move, hover tracking, and click routing for `RecBarWin`.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    EndPaint, InvalidateRect, SelectObject, HDC, PAINTSTRUCT, SRCCOPY,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::super::bar_draw::paint_bar;
use super::super::bar_layout::{hit_test, BarCmd};
use super::{BAR, CMD_TICK, FADE_TIMER, TICK_TIMER};

const WM_MOUSELEAVE: u32 = 0x02A3;

fn pt_in(lparam: LPARAM) -> (i32, i32) {
    (
        i32::from((lparam.0 & 0xFFFF) as u16 as i16),
        i32::from(((lparam.0 >> 16) & 0xFFFF) as u16 as i16),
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
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // SAFETY: BeginPaint/EndPaint on our own window.
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            BAR.with(|s| {
                if let Some(st) = s.borrow().as_ref() {
                    paint_buffered(hdc, st.layout.width, st.layout.height, |dc| {
                        paint_bar(dc, st.dpi, &st.view, &st.layout);
                    });
                }
            });
            // SAFETY: closes BeginPaint.
            let _ = unsafe { EndPaint(hwnd, &ps) };
        }
        // Every pixel is painted in WM_PAINT; erasing first would flash the class background.
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEMOVE => on_mouse_move(hwnd, lparam),
        WM_MOUSELEAVE => {
            BAR.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    st.tracking_leave = false;
                    st.view.hover_idx = None;
                    st.tip.hide();
                }
            });
            // SAFETY: invalidate our own window.
            let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
        }
        WM_LBUTTONDOWN => on_lbutton_down(hwnd, lparam),
        WM_LBUTTONUP => on_lbutton_up(lparam),
        WM_RBUTTONDOWN => {}
        WM_RBUTTONUP => on_rbutton_up(lparam),
        WM_TIMER if wparam.0 == FADE_TIMER => {
            BAR.with(|s| {
                if let Some(st) = s.borrow_mut().as_mut() {
                    if let Some(ref f) = st.fade {
                        if f.tick(hwnd, FADE_TIMER).is_some() {
                            st.fade = None;
                        }
                    }
                }
            });
        }
        WM_TIMER if wparam.0 == TICK_TIMER => {
            let target = BAR.with(|s| {
                let g = s.borrow();
                let st = g.as_ref()?;
                Some((st.owner, st.cmd_msg))
            });
            if let Some((owner, cmd_msg)) = target {
                // SAFETY: thread-safe PostMessageW to main owner window.
                let _ = unsafe { PostMessageW(Some(owner), cmd_msg, WPARAM(CMD_TICK), LPARAM(0)) };
            }
        }
        // SAFETY: default DefWindowProcW.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

/// Draws the whole bar off screen, then copies it in one step, so a repaint (the 250 ms timer,
/// hover changes) never shows a half-drawn bar. Falls back to drawing directly if GDI fails.
fn paint_buffered(hdc: HDC, w: i32, h: i32, draw: impl FnOnce(HDC)) {
    // SAFETY: a memory DC and bitmap compatible with the paint DC, selected, blitted and freed
    // within this call.
    unsafe {
        let mem = CreateCompatibleDC(Some(hdc));
        let bmp = CreateCompatibleBitmap(hdc, w.max(1), h.max(1));
        if mem.is_invalid() || bmp.is_invalid() {
            if !bmp.is_invalid() {
                let _ = DeleteObject(bmp.into());
            }
            if !mem.is_invalid() {
                let _ = DeleteDC(mem);
            }
            draw(hdc);
            return;
        }
        let old = SelectObject(mem, bmp.into());
        draw(mem);
        let _ = BitBlt(hdc, 0, 0, w, h, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
    }
}

fn on_mouse_move(hwnd: HWND, lparam: LPARAM) {
    let (x, y) = pt_in(lparam);
    let dragging = BAR.with(|s| s.borrow().as_ref().is_some_and(|st| st.dragging));
    if dragging {
        let mut cur = POINT::default();
        // SAFETY: moving our own window based on current cursor position.
        unsafe {
            if GetCursorPos(&mut cur).is_ok() {
                let (dx, dy) = BAR.with(|s| {
                    s.borrow()
                        .as_ref()
                        .map_or((0, 0), |st| (st.drag_dx, st.drag_dy))
                });
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    cur.x - dx,
                    cur.y - dy,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
        return;
    }
    let (need_paint, need_track) = BAR.with(|s| {
        let mut g = s.borrow_mut();
        let Some(st) = g.as_mut() else {
            return (false, false);
        };
        let next = hit_test(&st.layout.buttons, x, y);
        let changed = st.view.hover_idx != next;
        st.view.hover_idx = next;
        if changed {
            if let Some(btn) = next.and_then(|i| st.layout.buttons.get(i)) {
                st.tip.show_for(hwnd, btn.rect, st.dpi, &btn.tooltip);
            } else {
                st.tip.hide();
            }
        }
        let track = !st.tracking_leave;
        st.tracking_leave = true;
        (changed, track)
    });
    if need_track {
        let mut tme = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            dwHoverTime: 0,
        };
        // SAFETY: live struct for this window.
        let _ = unsafe { TrackMouseEvent(&mut tme) };
    }
    if need_paint {
        // SAFETY: invalidate our own window.
        let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
    }
}

fn on_lbutton_down(hwnd: HWND, lparam: LPARAM) {
    let (x, y) = pt_in(lparam);
    let mut cur = POINT::default();
    let mut rc = RECT::default();
    // SAFETY: querying cursor + window rect and capturing mouse on this window.
    unsafe {
        let _ = GetCursorPos(&mut cur);
        let _ = GetWindowRect(hwnd, &mut rc);
        SetCapture(hwnd);
    }
    BAR.with(|s| {
        if let Some(st) = s.borrow_mut().as_mut() {
            if let Some(f) = st.fade.take() {
                f.snap_opaque(hwnd, FADE_TIMER);
            }
            st.tip.hide();
            if let Some(idx) = hit_test(&st.layout.buttons, x, y) {
                st.pressed_idx = Some(idx);
                st.dragging = false;
            } else {
                st.pressed_idx = None;
                st.dragging = true;
                st.drag_dx = cur.x - rc.left;
                st.drag_dy = cur.y - rc.top;
            }
        }
    });
}

fn on_lbutton_up(lparam: LPARAM) {
    // SAFETY: releasing mouse capture on our own window.
    let _ = unsafe { ReleaseCapture() };
    let (x, y) = pt_in(lparam);
    let fire = BAR.with(|s| {
        let mut g = s.borrow_mut();
        let st = g.as_mut()?;
        st.dragging = false;
        let idx = st.pressed_idx.take()?;
        let hit = hit_test(&st.layout.buttons, x, y)?;
        (hit == idx).then(|| (st.owner, st.cmd_msg, st.layout.buttons[idx].cmd.encode()))
    });
    if let Some((owner, msg, code)) = fire {
        // SAFETY: posting button command to main UI window after dropping borrow.
        let _ = unsafe { PostMessageW(Some(owner), msg, WPARAM(code), LPARAM(0)) };
    }
}

fn on_rbutton_up(lparam: LPARAM) {
    let (x, y) = pt_in(lparam);
    let fire = BAR.with(|s| {
        let g = s.borrow();
        let st = g.as_ref()?;
        let idx = hit_test(&st.layout.buttons, x, y)?;
        let cmd = match st.layout.buttons[idx].cmd {
            BarCmd::ToggleSystemAudio => BarCmd::CycleSystemDevice,
            BarCmd::ToggleMicAudio => BarCmd::CycleMicDevice,
            _ => return None,
        };
        Some((st.owner, st.cmd_msg, cmd.encode()))
    });
    if let Some((owner, msg, code)) = fire {
        // SAFETY: posting device-cycle command to main UI window after dropping borrow.
        let _ = unsafe { PostMessageW(Some(owner), msg, WPARAM(code), LPARAM(0)) };
    }
}
