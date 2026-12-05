//! Transparent live-annotation overlay (`UpdateLayeredWindow` + toggleable `WS_EX_TRANSPARENT`).

use std::cell::RefCell;
use std::sync::{Arc, Mutex, Once};
use std::time::Instant;

use snaprkaps_core::Rect;
use snaprkaps_record::{InkBoard, InkTool, INK_COLORS};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

#[path = "ink_proc.rs"]
mod proc;
use proc::wndproc;

use super::layered::upload_bgra;

const LASER_TIMER: usize = 2;
const LASER_POLL_MS: u32 = 33;

pub(super) struct InkState {
    pub hwnd: HWND,
    pub rect: Rect,
    pub board: Arc<Mutex<InkBoard>>,
    pub t0: Instant,
    pub tool: InkTool,
    pub color_idx: usize,
    pub capture_input: bool,
    pub drawing: bool,
}

thread_local! {
    pub(super) static INK: RefCell<Option<InkState>> = const { RefCell::new(None) };
}

fn ensure_class() -> windows_core::Result<()> {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: registering static annotation overlay class.
        unsafe {
            if let Ok(inst) = GetModuleHandleW(None) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(wndproc),
                    hInstance: inst.into(),
                    hCursor: LoadCursorW(None, IDC_CROSS).unwrap_or_default(),
                    lpszClassName: w!("SnaprKaps.rec.ink"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
        }
    });
    Ok(())
}

pub struct RecInkWin {
    hwnd: HWND,
}

impl RecInkWin {
    pub fn create(
        rect: Rect,
        board: Arc<Mutex<InkBoard>>,
        t0: Instant,
    ) -> windows_core::Result<Self> {
        ensure_class()?;
        let base_ex =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        // SAFETY: creating topmost layered ink overlay (starts click-through).
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None)?.into();
            CreateWindowExW(
                base_ex,
                w!("SnaprKaps.rec.ink"),
                w!(""),
                WS_POPUP,
                rect.left,
                rect.top,
                rect.width().max(1),
                rect.height().max(1),
                None,
                None,
                Some(inst),
                None,
            )?
        };
        // SAFETY: prevent WGC monitor capture from double-recording the overlay; frames composite directly.
        let _ = unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) };
        INK.with(|s| {
            *s.borrow_mut() = Some(InkState {
                hwnd,
                rect,
                board,
                t0,
                tool: InkTool::Pen,
                color_idx: 0,
                capture_input: false,
                drawing: false,
            });
        });
        repaint_current();
        // SAFETY: showing overlay without activating it.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        Ok(Self { hwnd })
    }

    pub fn set_draw_mode(&self, on: bool) {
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
        INK.with(|s| {
            if let Some(st) = s.borrow_mut().as_mut() {
                st.capture_input = on;
                st.drawing = false;
            }
        });
        repaint_current();
    }

    pub fn set_tool(&self, tool: InkTool) {
        INK.with(|s| {
            if let Some(st) = s.borrow_mut().as_mut() {
                st.tool = tool;
            }
        });
    }

    pub fn set_color(&self, color_idx: usize) {
        INK.with(|s| {
            if let Some(st) = s.borrow_mut().as_mut() {
                st.color_idx = color_idx.min(INK_COLORS.len().saturating_sub(1));
            }
        });
    }

    pub fn set_rect(&self, rect: Rect) {
        let changed = INK.with(|s| {
            let mut g = s.borrow_mut();
            let Some(st) = g.as_mut() else { return false };
            if st.rect == rect {
                return false;
            }
            st.rect = rect;
            true
        });
        if changed {
            repaint_current();
        }
    }

    pub fn repaint(&self) {
        repaint_current();
    }

    pub fn show(&self) {
        // SAFETY: shows our own overlay window without stealing focus.
        let _ = unsafe { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE) };
    }

    pub fn hide(&self) {
        // SAFETY: hides our own window cleanly.
        let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }
}

impl Drop for RecInkWin {
    fn drop(&mut self) {
        // SAFETY: destroys our own timer and window cleanly.
        unsafe {
            let _ = KillTimer(Some(self.hwnd), LASER_TIMER);
            let _ = DestroyWindow(self.hwnd);
        }
        INK.with(|s| *s.borrow_mut() = None);
    }
}

pub(super) fn repaint_current() {
    let payload = INK.with(|s| {
        let g = s.borrow();
        let st = g.as_ref()?;
        let w = st.rect.width().max(1) as u32;
        let h = st.rect.height().max(1) as u32;
        let now_ms = st.t0.elapsed().as_millis() as u64;
        let bgra = st
            .board
            .lock()
            .ok()
            .map(|b| b.render_overlay_bgra(w, h, now_ms, st.capture_input))?;
        Some((st.hwnd, st.rect, bgra))
    });
    if let Some((hwnd, rect, bgra)) = payload {
        upload_bgra(hwnd, rect, &bgra);
    }
}
