//! Lightweight, capture-excluded A2 hover tooltip for the floating recording bar.

use std::cell::RefCell;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

use super::bar_gdi::{draw_text, fill_solid, measure_text, BG_SURFACE, LINE_SUBTLE, TEXT_PRIMARY};
use super::bar_layout::scale_px;
use super::win_util::work_area_for_hwnd;

thread_local! {
    static TIP_DATA: RefCell<(String, u32)> = const { RefCell::new((String::new(), 96)) };
}

extern "system" fn tip_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let mut rc = RECT::default();
            // SAFETY: BeginPaint/EndPaint on our own tooltip window.
            let hdc = unsafe {
                let hdc = BeginPaint(hwnd, &mut ps);
                let _ = GetClientRect(hwnd, &mut rc);
                hdc
            };
            TIP_DATA.with(|d| {
                let (text, dpi) = &*d.borrow();
                let s = |v: i32| scale_px(v, *dpi);
                // SAFETY: live DC inside BeginPaint.
                unsafe {
                    fill_solid(hdc, rc, BG_SURFACE);
                    let pen = CreatePen(
                        PS_SOLID,
                        1,
                        windows::Win32::Foundation::COLORREF(LINE_SUBTLE),
                    );
                    let old_p = SelectObject(hdc, pen.into());
                    let old_b = SelectObject(hdc, GetStockObject(NULL_BRUSH));
                    let _ = Rectangle(hdc, 0, 0, rc.right, rc.bottom);
                    SelectObject(hdc, old_b);
                    SelectObject(hdc, old_p);
                    let _ = DeleteObject(pen.into());

                    SetBkMode(hdc, TRANSPARENT);
                    let mut tr = rc;
                    draw_text(hdc, text, &mut tr, s(11), 400, TEXT_PRIMARY, "Segoe UI");
                }
            });
            // SAFETY: closes BeginPaint.
            let _ = unsafe { EndPaint(hwnd, &ps) };
        }
        // SAFETY: default DefWindowProcW.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

fn ensure_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: static class registration for recording bar tooltips.
        unsafe {
            if let Ok(inst) = GetModuleHandleW(None) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(tip_wndproc),
                    hInstance: inst.into(),
                    lpszClassName: w!("SnaprKaps.rec.tip"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
        }
    });
}

pub(super) struct RecBarTip {
    hwnd: Option<HWND>,
}

impl RecBarTip {
    pub fn new() -> Self {
        Self { hwnd: None }
    }

    fn ensure_hwnd(&mut self) -> Option<HWND> {
        if let Some(h) = self.hwnd {
            return Some(h);
        }
        ensure_class();
        // SAFETY: creates non-activating, click-through, capture-excluded tooltip popup.
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None).ok()?.into();
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                w!("SnaprKaps.rec.tip"),
                w!(""),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(inst),
                None,
            )
            .ok()?
        };
        let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_ROUND;
        // SAFETY: excludes tooltip from recordings and requests Win11 rounded corners.
        unsafe {
            let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            );
        }
        self.hwnd = Some(hwnd);
        Some(hwnd)
    }

    pub fn show_for(&mut self, bar_hwnd: HWND, btn_rect: RECT, dpi: u32, text: &str) {
        if text.is_empty() {
            self.hide();
            return;
        }
        let Some(hwnd) = self.ensure_hwnd() else {
            return;
        };
        let s = |v: i32| scale_px(v, dpi);
        // SAFETY: queries screen DC and bar window rect for tooltip placement.
        let (tw, th, bar_rc) = unsafe {
            let screen = GetDC(None);
            let (mw, _) = measure_text(screen, text, s(11), 400, "Segoe UI");
            let _ = ReleaseDC(None, screen);
            let mut bar_rc = RECT::default();
            let _ = GetWindowRect(bar_hwnd, &mut bar_rc);
            ((mw + s(16)).max(s(36)), s(24), bar_rc)
        };
        let work = work_area_for_hwnd(bar_hwnd);
        let cx = bar_rc.left + (btn_rect.left + btn_rect.right) / 2;
        let x = (cx - tw / 2).clamp(
            work.left + s(4),
            (work.right - tw - s(4)).max(work.left + s(4)),
        );
        let below = bar_rc.bottom + s(6);
        let y = if below + th <= work.bottom - s(4) {
            below
        } else {
            (bar_rc.top - th - s(6)).max(work.top + s(4))
        };
        TIP_DATA.with(|d| *d.borrow_mut() = (text.to_string(), dpi));
        // SAFETY: moves and shows our non-activating tooltip without stealing focus.
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                x,
                y,
                tw,
                th,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }

    pub fn hide(&self) {
        if let Some(hwnd) = self.hwnd {
            // SAFETY: hides our own tooltip window.
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
        }
    }
}

impl Drop for RecBarTip {
    fn drop(&mut self) {
        if let Some(hwnd) = self.hwnd.take() {
            // SAFETY: destroys our own tooltip window.
            let _ = unsafe { DestroyWindow(hwnd) };
        }
        TIP_DATA.with(|d| d.borrow_mut().0.clear());
    }
}
