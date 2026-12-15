//! Draggable floating control pill for screen recording (`WDA_EXCLUDEFROMCAPTURE`).

use std::cell::RefCell;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

#[path = "bar_proc.rs"]
mod proc;
use proc::wndproc;

use super::bar_layout::{layout_bar, BarLayout, BarViewState};
use super::bar_tip::RecBarTip;
use super::win_util::work_area_for_hwnd;
use snaprkaps_core::Rect;

pub const CMD_TICK: usize = 999;
pub const CMD_FRAME_CHANGED: usize = 998;
const TICK_TIMER: usize = 1;
pub(super) const FADE_TIMER: usize = 2;

pub(super) struct WinState {
    pub owner: HWND,
    pub cmd_msg: u32,
    pub dpi: u32,
    pub view: BarViewState,
    pub layout: BarLayout,
    pub tip: RecBarTip,
    pub pressed_idx: Option<usize>,
    pub dragging: bool,
    pub drag_dx: i32,
    pub drag_dy: i32,
    pub tracking_leave: bool,
    pub fade: Option<crate::fade_win::WinFade>,
}

thread_local! {
    pub(super) static BAR: RefCell<Option<WinState>> = const { RefCell::new(None) };
}

fn ensure_class() -> windows_core::Result<()> {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: static class registration for floating recording bar.
        unsafe {
            if let Ok(inst) = GetModuleHandleW(None) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(wndproc),
                    hInstance: inst.into(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: w!("SnaprKaps.rec.bar"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
        }
    });
    Ok(())
}

pub struct RecBarWin {
    hwnd: HWND,
}

impl RecBarWin {
    pub fn create(
        owner: HWND,
        cmd_msg: u32,
        x: i32,
        y: i32,
        dpi: u32,
        view: BarViewState,
    ) -> windows_core::Result<Self> {
        ensure_class()?;
        let layout = layout_bar(&view, dpi);
        // SAFETY: creating our own non-activating topmost tool window.
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None)?.into();
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("SnaprKaps.rec.bar"),
                w!("SnaprKaps Recorder"),
                WS_POPUP,
                x,
                y,
                layout.width,
                layout.height,
                None,
                None,
                Some(inst),
                None,
            )?
        };
        let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
        crate::host::exclude_from_capture(hwnd);
        // SAFETY: requests Win11 rounded corners on our floating control bar.
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            );
        }
        let fade = crate::fade_win::WinFade::start_enter(
            hwnd,
            FADE_TIMER,
            RECT {
                left: x,
                top: y,
                right: x + layout.width,
                bottom: y + layout.height,
            },
            4,
            120.0,
            crate::host::system_animations(),
        );
        BAR.with(|s| {
            *s.borrow_mut() = Some(WinState {
                owner,
                cmd_msg,
                dpi,
                view,
                layout,
                tip: RecBarTip::new(),
                pressed_idx: None,
                dragging: false,
                drag_dx: 0,
                drag_dy: 0,
                tracking_leave: false,
                fade,
            });
        });
        // SAFETY: starts 250 ms UI timer on our already positioned and shown bar window.
        unsafe {
            SetTimer(Some(hwnd), TICK_TIMER, 250, None);
        }
        Ok(Self { hwnd })
    }

    pub fn update(&self, mut view: BarViewState) {
        let resized = BAR.with(|s| {
            let mut guard = s.borrow_mut();
            let st = guard.as_mut()?;
            if let Some(f) = st.fade.take() {
                f.snap_opaque(self.hwnd, FADE_TIMER);
            }
            // SAFETY: query current DPI on our own live window.
            let dpi = unsafe { GetDpiForWindow(self.hwnd).max(96) };
            let layout = layout_bar(&view, dpi);
            // Preserve active button hover highlight across timer updates.
            view.hover_idx = st.view.hover_idx.filter(|&i| i < layout.buttons.len());
            let old = (st.layout.width, st.layout.height);
            let next_sz = (layout.width, layout.height);
            st.dpi = dpi;
            st.view = view;
            st.layout = layout;
            if st.view.hover_idx.is_none() {
                st.tip.hide();
            }
            (old != next_sz).then_some((old.0, next_sz))
        });
        // SAFETY: resize/reposition/repaint our own live window without activating it.
        unsafe {
            if let Some((old_w, (nw, nh))) = resized {
                let mut rc = RECT::default();
                let _ = GetWindowRect(self.hwnd, &mut rc);
                let work = work_area_for_hwnd(self.hwnd);
                let (x, y) = resized_origin(rc.left, rc.top, old_w, (nw, nh), work);
                let flags = if (x, y) == (rc.left, rc.top) {
                    SWP_NOMOVE | SWP_NOACTIVATE
                } else {
                    SWP_NOACTIVATE
                };
                let _ = SetWindowPos(self.hwnd, Some(HWND_TOPMOST), x, y, nw, nh, flags);
            }
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    /// True if the mouse pointer is over the bar.
    pub fn contains_cursor(&self) -> bool {
        let (mut pt, mut rc) = (
            windows::Win32::Foundation::POINT::default(),
            RECT::default(),
        );
        // SAFETY: plain queries with live out-pointers on our own window.
        let ok =
            unsafe { GetCursorPos(&mut pt).is_ok() && GetWindowRect(self.hwnd, &mut rc).is_ok() };
        ok && (rc.left..rc.right).contains(&pt.x) && (rc.top..rc.bottom).contains(&pt.y)
    }

    pub fn hide(&self) {
        crate::fade_win::cancel_timer_and_opaque(self.hwnd, FADE_TIMER);
        BAR.with(|s| {
            if let Some(st) = s.borrow_mut().as_mut() {
                st.fade = None;
                st.tip.hide();
            }
        });
        // SAFETY: hides our own window cleanly.
        let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
    }
}

impl Drop for RecBarWin {
    fn drop(&mut self) {
        // SAFETY: stops timers and destroys our own window.
        unsafe {
            let _ = KillTimer(Some(self.hwnd), TICK_TIMER);
            let _ = KillTimer(Some(self.hwnd), FADE_TIMER);
            let _ = DestroyWindow(self.hwnd);
        }
        BAR.with(|s| *s.borrow_mut() = None);
    }
}

/// Where the bar goes after it changes size: its centre stays put (so it does not drift sideways
/// when the buttons change), and it stays inside the monitor work area (above the taskbar).
/// Integer halving truncates toward zero both ways, so growing then shrinking back returns to the
/// same spot.
fn resized_origin(left: i32, top: i32, old_w: i32, (w, h): (i32, i32), work: Rect) -> (i32, i32) {
    let x = (left + (old_w - w) / 2).clamp(work.left, (work.right - w).max(work.left));
    let y = top.clamp(work.top, (work.bottom - h).max(work.top));
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect::new(0, 0, 1920, 1040);

    #[test]
    fn bar_keeps_its_centre_when_it_resizes() {
        // 300 wide at x=810 (centre 960) shrinks to 251 and grows back.
        let (x, _) = resized_origin(810, 900, 300, (251, 40), WORK);
        assert!(
            (2 * x + 251 - 1920).abs() <= 1,
            "centre stays at 960, x = {x}"
        );
        let (back, _) = resized_origin(x, 900, 251, (300, 40), WORK);
        assert_eq!(back, 810, "round trip returns to the same spot");
    }

    #[test]
    fn bar_stays_inside_the_work_area_when_it_grows() {
        let (x, y) = resized_origin(1700, 1000, 200, (400, 80), WORK);
        assert_eq!((x, y), (1520, 960));
        let (x, _) = resized_origin(0, 10, 200, (400, 40), WORK);
        assert_eq!(x, 0);
    }
}
