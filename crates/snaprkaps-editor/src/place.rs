//! Where a new editor window goes and how big it is, its dark title bar, and the Windows
//! display language.

use std::ffi::c_void;

use snaprkaps_annotate::Image;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmEnableBlurBehindWindow, DwmSetWindowAttribute, DWMSBT_MAINWINDOW, DWMWA_CAPTION_COLOR,
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWM_BB_BLURREGION,
    DWM_BB_ENABLE, DWM_BLURBEHIND,
};
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, DeleteObject, GetMonitorInfoW, MonitorFromPoint, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, WS_EX_APPWINDOW, WS_OVERLAPPEDWINDOW};

use crate::deck;
use crate::prefs_ui::titlebar;

/// Client height in points that shows the panel's options and its preview.
const PANEL_HEIGHT: f32 = 660.0;

fn cursor_monitor() -> (RECT, f32, i32, i32) {
    let mut pt = POINT::default();
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dpi, mut dpi_y) = (96u32, 96u32);
    // SAFETY: plain queries with valid out pointers.
    unsafe {
        let _ = GetCursorPos(&mut pt);
        let mon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    }
    let dpi = dpi.max(96);
    let mut frame = RECT::default();
    // SAFETY: valid in/out pointer; plain computation.
    let _ = unsafe {
        AdjustWindowRectExForDpi(&mut frame, WS_OVERLAPPEDWINDOW, false, WS_EX_APPWINDOW, dpi)
    };
    (
        mi.rcWork,
        dpi as f32 / 96.0,
        frame.right - frame.left,
        frame.bottom - frame.top,
    )
}

fn center_in(work: RECT, w: i32, h: i32) -> RECT {
    let left = work.left + (work.right - work.left - w) / 2;
    let top = work.top + (work.bottom - work.top - h) / 2;
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

/// Centered window rectangle for a fixed point size `(w_pt, h_pt)` on the monitor under cursor.
pub fn centered(w_pt: f32, h_pt: f32) -> RECT {
    let (work, ppp, fw, fh) = cursor_monitor();
    let max_w = (work.right - work.left).max(1);
    let max_h = (work.bottom - work.top).max(1);
    let w = (((w_pt * ppp).ceil() as i32) + fw).min(max_w);
    let h = (((h_pt * ppp).ceil() as i32) + fh).min(max_h);
    center_in(work, w, h)
}

/// The window's outer rectangle on the monitor under the cursor, centred in its work area:
/// the image at one image pixel per screen pixel between the bars when that fits, otherwise
/// as large as the work area (the canvas then opens fitted). With the Frame panel open, the
/// window also makes room for it.
pub fn placement(img: &Image, colors: usize, panel: bool) -> RECT {
    let (work, ppp, fw, fh) = cursor_monitor();
    let (max_w, max_h) = (work.right - work.left, work.bottom - work.top);
    let max = (max_w - fw, max_h - fh);
    let mut size = client_size(img, ppp, max, colors);
    if panel {
        size = with_panel(size, ppp, max);
    }
    center_in(work, size.0 + fw, size.1 + fh)
}

/// Client size in pixels for `img` at `ppp` pixels per point, at most `max`.
pub fn client_size(img: &Image, ppp: f32, max: (i32, i32), colors: usize) -> (i32, i32) {
    let pixels = |points: f32| (points * ppp).ceil() as i32;
    let min_w = pixels(deck::MIN_SIZE.x).min(max.0);
    let w = img.width as i32 + pixels(2.0 * deck::SIDE);
    let w = w.clamp(min_w, max.0.max(min_w));
    let (top, bottom) = deck::room(w as f32 / ppp, colors);
    let max_h = max.1.max(1);
    let min_h = pixels(deck::MIN_SIZE.y).min(max_h);
    let h = img.height as i32 + pixels(titlebar::HEIGHT + top + bottom);
    let h = h.clamp(min_h, max_h);
    (w, h)
}

/// Room beside the picture for the Frame panel, and tall enough to see its preview.
fn with_panel((w, h): (i32, i32), ppp: f32, max: (i32, i32)) -> (i32, i32) {
    let wider = w + (deck::PANEL_ROOM * ppp).ceil() as i32;
    let tall = h.max((PANEL_HEIGHT * ppp).ceil() as i32);
    (wider.min(max.0.max(1)), tall.min(max.1.max(1)))
}

fn colorref(c: egui::Color32) -> COLORREF {
    COLORREF(c.r() as u32 | (c.g() as u32) << 8 | (c.b() as u32) << 16)
}

/// Puts Windows' frosted glass (Mica) behind the window and lets its pixels' alpha show it. `false`
/// before Windows 11 22H2, where the window has to stay opaque. With "Transparency effects"
/// off, Windows draws its own solid colour instead.
pub fn glass(hwnd: HWND) -> bool {
    let kind = DWMSBT_MAINWINDOW;
    // SAFETY: each pointer is to a live local of the size passed; the region is freed here.
    unsafe {
        let set = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            std::ptr::from_ref(&kind).cast(),
            4,
        );
        if set.is_err() {
            return false;
        }
        // An empty blur region turns on per-pixel alpha without any blur of its own.
        let region = CreateRectRgn(0, 0, -1, -1);
        let alpha = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: true.into(),
            hRgnBlur: region,
            ..Default::default()
        };
        let on = DwmEnableBlurBehindWindow(hwnd, &alpha).is_ok();
        let _ = DeleteObject(region.into());
        on
    }
}

/// A dark title bar in the window's colour (Windows 11; older builds ignore the colours).
pub fn dark_title(hwnd: HWND, caption: egui::Color32, text: egui::Color32) {
    let on: i32 = 1;
    let caption = colorref(caption);
    let text = colorref(text);
    // SAFETY: each pointer is to a live local of the size passed.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &on as *const i32 as *const c_void,
            4,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption as *const COLORREF as *const c_void,
            4,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            &text as *const COLORREF as *const c_void,
            4,
        );
    }
}

/// `th` on a Thai Windows, otherwise `en`.
pub fn pick<'a>(th: &'a str, en: &'a str) -> &'a str {
    if thai_ui() {
        th
    } else {
        en
    }
}

/// The interface is English only (owner decision 2026-12-15, SNAPR-017), whatever language Windows uses.
pub fn thai_ui() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(w: u32, h: u32) -> Image {
        Image::from_bgra(w, h, vec![0; (w * h * 4) as usize]).expect("image")
    }

    #[test]
    fn english_ui_is_used_on_every_windows_language() {
        assert!(!thai_ui());
    }

    #[test]
    fn a_small_image_gets_a_window_that_fits_it() {
        let (w, h) = client_size(&img(800, 500), 1.0, (1900, 1000), 8);
        assert_eq!(w, 848);
        let (top, bottom) = deck::room(848.0, 8);
        assert_eq!(h, 534 + (top + bottom) as i32);
    }

    #[test]
    fn a_tiny_image_still_gets_room_for_the_bars() {
        let (w, _) = client_size(&img(50, 50), 1.5, (1900, 1000), 8);
        assert_eq!(w, (deck::MIN_SIZE.x * 1.5).ceil() as i32);
    }

    #[test]
    fn a_large_image_is_limited_to_the_work_area() {
        assert_eq!(
            client_size(&img(3840, 2160), 1.25, (1900, 1000), 8),
            (1900, 1000)
        );
    }

    #[test]
    fn the_frame_panel_gets_its_own_room_within_the_work_area() {
        assert_eq!(with_panel((640, 440), 1.0, (1900, 1000)), (932, 660));
        assert_eq!(with_panel((1800, 900), 1.0, (1900, 1000)), (1900, 900));
        assert_eq!(with_panel((640, 440), 1.5, (800, 600)), (800, 600));
    }

    #[test]
    fn tiny_high_dpi_work_area_does_not_panic() {
        let (w, h) = client_size(&img(800, 500), 2.0, (400, 300), 8);
        assert!(w <= 400 && h <= 300);
    }
}
