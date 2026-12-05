//! Click-through / interactive Setup layered outer border (`WDA_EXCLUDEFROMCAPTURE`).

use std::cell::RefCell;
use std::sync::Once;

use snaprkaps_core::Rect;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

use super::bar_win::CMD_FRAME_CHANGED;
use super::frame_geom::{apply_drag, frame_outer_rect, hit_frame_handle, DragHandle};
use super::frame_paint::paint_frame_pixels;
use super::layered::upload_bgra;

struct FrameState {
    hwnd: HWND,
    owner: HWND,
    cmd_msg: u32,
    target: Rect,
    monitor: Rect,
    color_bgr: u32,
    interactive: bool,
    drag: Option<(DragHandle, Rect, i32, i32)>,
}

thread_local! {
    static FRAME: RefCell<Option<FrameState>> = const { RefCell::new(None) };
}

fn ensure_class() -> windows_core::Result<()> {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: registering static recording frame class.
        unsafe {
            if let Ok(inst) = GetModuleHandleW(None) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(wndproc),
                    hInstance: inst.into(),
                    lpszClassName: w!("SnaprKaps.rec.frame"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
        }
    });
    Ok(())
}

pub struct RecFrameWin {
    hwnd: HWND,
}

impl RecFrameWin {
    pub fn create(
        owner: HWND,
        cmd_msg: u32,
        target: Rect,
        monitor: Rect,
        color_bgr: u32,
        interactive: bool,
    ) -> windows_core::Result<Self> {
        ensure_class()?;
        let win_rect = frame_outer_rect(target, monitor, interactive);
        let mut ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if !interactive {
            ex |= WS_EX_TRANSPARENT;
        }
        // SAFETY: creating topmost layered border window.
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None)?.into();
            CreateWindowExW(
                ex,
                w!("SnaprKaps.rec.frame"),
                w!(""),
                WS_POPUP,
                win_rect.left,
                win_rect.top,
                win_rect.width().max(1),
                win_rect.height().max(1),
                None,
                None,
                Some(inst),
                None,
            )?
        };
        // SAFETY: excludes border frame from captures/recordings.
        let _ = unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) };
        FRAME.with(|f| {
            *f.borrow_mut() = Some(FrameState {
                hwnd,
                owner,
                cmd_msg,
                target,
                monitor,
                color_bgr,
                interactive,
                drag: None,
            });
        });
        paint_current();
        // SAFETY: showing without taking focus.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        Ok(Self { hwnd })
    }

    pub fn set_interactive(&mut self, on: bool, color_bgr: u32) {
        // SAFETY: toggling WS_EX_TRANSPARENT on our own window.
        unsafe {
            let ex = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
            let next = if on {
                ex & !(WS_EX_TRANSPARENT.0 as isize)
            } else {
                ex | (WS_EX_TRANSPARENT.0 as isize)
            };
            let _ = SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, next);
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        FRAME.with(|f| {
            if let Some(st) = f.borrow_mut().as_mut() {
                st.interactive = on;
                st.color_bgr = color_bgr;
                st.drag = None;
            }
        });
        paint_current();
    }

    pub fn redraw(&self, target: Rect, color_bgr: u32) {
        FRAME.with(|f| {
            if let Some(st) = f.borrow_mut().as_mut() {
                st.target = target;
                st.color_bgr = color_bgr;
            }
        });
        paint_current();
    }

    pub fn update(&mut self, target: Rect, monitor: Rect, color_bgr: u32) {
        FRAME.with(|f| {
            if let Some(st) = f.borrow_mut().as_mut() {
                st.target = target;
                st.monitor = monitor;
                st.color_bgr = color_bgr;
            }
        });
        paint_current();
    }

    pub fn target_rect(&self) -> Rect {
        FRAME.with(|f| {
            f.borrow()
                .as_ref()
                .map_or_else(|| Rect::new(0, 0, 0, 0), |st| st.target)
        })
    }

    pub fn show(&self) {
        // SAFETY: shows our own window without activating it.
        let _ = unsafe { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE) };
    }

    pub fn hide(&self) {
        // SAFETY: hides our own window.
        let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }
}

impl Drop for RecFrameWin {
    fn drop(&mut self) {
        // SAFETY: destroys our own window cleanly.
        let _ = unsafe { DestroyWindow(self.hwnd) };
        FRAME.with(|f| *f.borrow_mut() = None);
    }
}

fn paint_current() {
    let payload = FRAME.with(|f| {
        let g = f.borrow();
        let st = g.as_ref()?;
        let outer = frame_outer_rect(st.target, st.monitor, st.interactive);
        let pixels = paint_frame_pixels(st.target, outer, st.color_bgr, st.interactive);
        Some((st.hwnd, outer, pixels))
    });
    if let Some((hwnd, outer, pixels)) = payload {
        upload_bgra(hwnd, outer, &pixels);
    }
}

fn cursor_for(handle: Option<DragHandle>) -> windows::core::PCWSTR {
    match handle {
        Some(DragHandle::Nw | DragHandle::Se) => IDC_SIZENWSE,
        Some(DragHandle::Ne | DragHandle::Sw) => IDC_SIZENESW,
        Some(DragHandle::N | DragHandle::S) => IDC_SIZENS,
        Some(DragHandle::W | DragHandle::E) => IDC_SIZEWE,
        _ => IDC_SIZEALL,
    }
}

fn handle_at_cursor() -> Option<(DragHandle, POINT)> {
    let mut cur = POINT::default();
    // SAFETY: plain cursor query on current desktop.
    if unsafe { GetCursorPos(&mut cur) }.is_err() {
        return None;
    }
    let handle = FRAME.with(|f| {
        let g = f.borrow();
        let st = g.as_ref()?;
        if !st.interactive {
            return None;
        }
        let outer = frame_outer_rect(st.target, st.monitor, true);
        hit_frame_handle(
            cur.x - outer.left,
            cur.y - outer.top,
            outer.width(),
            outer.height(),
        )
    })?;
    Some((handle, cur))
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_SETCURSOR => {
            if let Some((handle, _)) = handle_at_cursor() {
                // SAFETY: loading standard system sizing cursor for interactive hover.
                unsafe {
                    if let Ok(cur) = LoadCursorW(None, cursor_for(Some(handle))) {
                        SetCursor(Some(cur));
                        return LRESULT(1);
                    }
                }
            }
        }
        WM_LBUTTONDOWN => {
            if let Some((handle, cur)) = handle_at_cursor() {
                FRAME.with(|f| {
                    if let Some(st) = f.borrow_mut().as_mut() {
                        st.drag = Some((handle, st.target, cur.x, cur.y));
                    }
                });
                // SAFETY: capturing mouse input while resizing/moving our frame.
                unsafe { SetCapture(hwnd) };
                return LRESULT(0);
            }
        }
        WM_MOUSEMOVE => {
            let mut cur = POINT::default();
            // SAFETY: reading cursor position while dragging interactive frame.
            if unsafe { GetCursorPos(&mut cur) }.is_ok() {
                let notify = FRAME.with(|f| {
                    let mut g = f.borrow_mut();
                    let st = g.as_mut()?;
                    let (handle, start, sx, sy) = st.drag?;
                    let next = apply_drag(start, handle, cur.x - sx, cur.y - sy, st.monitor);
                    (next != st.target).then(|| {
                        st.target = next;
                        (st.owner, st.cmd_msg)
                    })
                });
                if let Some((owner, cmd_msg)) = notify {
                    paint_current();
                    // SAFETY: notifying app controller that setup target rect changed.
                    let _ = unsafe {
                        PostMessageW(Some(owner), cmd_msg, WPARAM(CMD_FRAME_CHANGED), LPARAM(0))
                    };
                }
            }
            return LRESULT(0);
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            FRAME.with(|f| {
                if let Some(st) = f.borrow_mut().as_mut() {
                    st.drag = None;
                }
            });
            if msg == WM_LBUTTONUP {
                // SAFETY: releasing mouse capture at end of frame drag.
                let _ = unsafe { ReleaseCapture() };
            }
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY: plain default window procedure.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
