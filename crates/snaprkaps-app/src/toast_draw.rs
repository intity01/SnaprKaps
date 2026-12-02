//! Where the toast goes and how it is drawn: the thumbnail, and for a saved file a caption
//! with the file name and its folder under it. Plain GDI.

use std::path::Path;

use snaprkaps_annotate::Image;
use windows::core::HSTRING;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

/// Largest thumbnail, in logical pixels, and the gap to the work-area edge.
const MAX_W: i32 = 280;
const MAX_H: i32 = 180;
const MARGIN: i32 = 16;
/// Height of the caption under a saved file's thumbnail, and its narrowest width.
pub const CAPTION_H: i32 = 46;
const CAPTION_MIN_W: i32 = 240;

/// Thumbnail size that fits `MAX_W` x `MAX_H` at the monitor's DPI, keeping the aspect.
pub fn thumb_size(w: u32, h: u32, dpi: u32) -> (i32, i32) {
    let max_w = MAX_W * dpi as i32 / 96;
    let max_h = MAX_H * dpi as i32 / 96;
    let (w, h) = (w.max(1) as f64, h.max(1) as f64);
    let k = (max_w as f64 / w).min(max_h as f64 / h).min(1.0);
    (
        ((w * k).round() as i32).max(1),
        ((h * k).round() as i32).max(1),
    )
}

/// The toast's size: the thumbnail, plus the caption when `caption` (never narrower than
/// the caption needs).
pub fn toast_size(w: u32, h: u32, dpi: u32, caption: bool) -> (i32, i32) {
    let (tw, th) = thumb_size(w, h, dpi);
    let s = |v: i32| v * dpi as i32 / 96;
    // A tiny picture still gets a toast with room for the close button beside the click.
    let least = s(crate::toast_close::MIN_TOAST);
    if !caption {
        return (tw.max(least), th.max(least));
    }
    (tw.max(s(CAPTION_MIN_W)), th + s(CAPTION_H))
}

/// Bottom-right of the work area of the monitor containing `at`.
pub fn place(img: &Image, at: POINT, caption: bool) -> RECT {
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: plain queries with valid out pointers.
    unsafe {
        let mon = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    }
    let (tw, th) = toast_size(img.width, img.height, dx, caption);
    let m = MARGIN * dx as i32 / 96;
    let work = mi.rcWork;
    RECT {
        left: work.right - m - tw,
        top: work.bottom - m - th,
        right: work.right - m,
        bottom: work.bottom - m,
    }
}

fn text(hdc: HDC, s: &str, r: &mut RECT, px: i32, weight: i32, color: u32) {
    let face = HSTRING::from("Segoe UI");
    // SAFETY: a font created, selected, used and deleted within this call on `hdc`.
    unsafe {
        let font = CreateFontW(
            -px,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            0,
            &face,
        );
        let old = SelectObject(hdc, font.into());
        SetTextColor(hdc, COLORREF(color));
        let mut w: Vec<u16> = s.encode_utf16().collect();
        DrawTextW(
            hdc,
            &mut w,
            r,
            DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | DT_LEFT,
        );
        SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }
}

/// Draws the toast for `img`, with the caption for `saved` when it is a saved file.
pub fn paint(hwnd: HWND, hdc: HDC, img: &Image, saved: Option<&Path>) {
    let mut rc = RECT::default();
    // SAFETY: plain queries on our own window.
    let dpi = unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
        GetDpiForWindow(hwnd).max(96) as i32
    };
    let s = |v: i32| v * dpi / 96;
    let cap = if saved.is_some() { s(CAPTION_H) } else { 0 };
    let (tw, th) = thumb_size(img.width, img.height, dpi as u32);
    let left = (rc.right - tw) / 2;
    let top = (rc.bottom - cap - th).max(0) / 2;
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: img.width as i32,
            biHeight: -(img.height as i32), // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: drawing on a DC from BeginPaint; the DIB pointer and header are valid for the
    // call; GDI objects are created and deleted here.
    unsafe {
        let bg = CreateSolidBrush(COLORREF(0x001B_1818));
        FillRect(hdc, &rc, bg);
        let _ = DeleteObject(bg.into());
        SetStretchBltMode(hdc, HALFTONE);
        let _ = SetBrushOrgEx(hdc, 0, 0, None);
        StretchDIBits(
            hdc,
            left,
            top,
            tw,
            th,
            0,
            0,
            img.width as i32,
            img.height as i32,
            Some(img.data.as_ptr().cast()),
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
        if let Some(path) = saved {
            SetBkMode(hdc, TRANSPARENT);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default();
            let folder = path
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            let mut r = RECT {
                left: s(10),
                top: th + s(6),
                right: rc.right - s(10),
                bottom: th + s(24),
            };
            text(
                hdc,
                &format!("Saved {name}"),
                &mut r,
                s(13),
                600,
                0x00F7_F5F5,
            );
            let mut r = RECT {
                left: s(10),
                top: th + s(24),
                right: rc.right - s(10),
                bottom: th + cap,
            };
            text(hdc, &folder, &mut r, s(12), 400, 0x00AE_A3A3);
        }
        // A thin accent border so a white capture still reads as a card.
        let pen = CreatePen(PS_SOLID, 1, COLORREF(0x00F0_8A3D));
        let old_pen = SelectObject(hdc, pen.into());
        let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));
        let _ = Rectangle(hdc, 0, 0, rc.right, rc.bottom);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(pen.into());
    }
}

/// Bottom-right notice toast (e.g. WGC app capture failure).
pub fn place_notice(at: POINT) -> RECT {
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: plain queries with valid out pointers.
    unsafe {
        let mon = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    }
    let s = |v: i32| v * dx as i32 / 96;
    let (w, h, m) = (s(320), s(74), s(MARGIN));
    let work = mi.rcWork;
    RECT {
        left: work.right - m - w,
        top: work.bottom - m - h,
        right: work.right - m,
        bottom: work.bottom - m,
    }
}

pub fn paint_notice(hwnd: HWND, hdc: HDC, title: &str, body: &str) {
    let mut rc = RECT::default();
    // SAFETY: plain queries on our own window.
    let dpi = unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
        GetDpiForWindow(hwnd).max(96) as i32
    };
    let s = |v: i32| v * dpi / 96;
    // SAFETY: drawing card with coral accent stripe and warning text on BeginPaint HDC.
    unsafe {
        let bg = CreateSolidBrush(COLORREF(0x0023_1F1F));
        FillRect(hdc, &rc, bg);
        let _ = DeleteObject(bg.into());

        let bar = RECT {
            left: 0,
            top: 0,
            right: s(4),
            bottom: rc.bottom,
        };
        let coral = CreateSolidBrush(COLORREF(0x0066_7AFF));
        FillRect(hdc, &bar, coral);
        let _ = DeleteObject(coral.into());

        SetBkMode(hdc, TRANSPARENT);
        let mut r1 = RECT {
            left: s(14),
            top: s(12),
            // Clear of the close button.
            right: rc.right - s(32),
            bottom: s(34),
        };
        text(hdc, title, &mut r1, s(14), 600, 0x00DC_E3E6);
        let mut r2 = RECT {
            left: s(14),
            top: s(36),
            right: rc.right - s(10),
            bottom: rc.bottom - s(10),
        };
        text(hdc, body, &mut r2, s(12), 400, 0x00BA_C1C4);

        let pen = CreatePen(PS_SOLID, 1, COLORREF(0x003C_3636));
        let old_p = SelectObject(hdc, pen.into());
        let old_b = SelectObject(hdc, GetStockObject(NULL_BRUSH));
        let _ = Rectangle(hdc, 0, 0, rc.right, rc.bottom);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        let _ = DeleteObject(pen.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnails_fit_and_keep_aspect() {
        assert_eq!(thumb_size(1920, 1080, 96), (280, 158));
        assert_eq!(thumb_size(1080, 1920, 96), (101, 180));
        assert_eq!(thumb_size(100, 50, 96), (100, 50)); // never enlarged
        assert_eq!(thumb_size(1920, 1080, 144), (420, 236));
        assert_eq!(thumb_size(5000, 1, 96), (280, 1));
    }

    #[test]
    fn a_saved_file_gets_room_for_its_caption() {
        assert_eq!(toast_size(1920, 1080, 96, false), (280, 158));
        assert_eq!(toast_size(1920, 1080, 96, true), (280, 158 + CAPTION_H));
        // A narrow capture still leaves the file name readable.
        assert_eq!(
            toast_size(50, 50, 96, true),
            (CAPTION_MIN_W, 50 + CAPTION_H)
        );
        assert_eq!(toast_size(50, 50, 192, true).0, CAPTION_MIN_W * 2);
        // A tiny capture gets the smallest toast that fits the close button.
        let least = crate::toast_close::MIN_TOAST;
        assert_eq!(toast_size(8, 8, 96, false), (least, least));
        assert_eq!(toast_size(400, 10, 96, false), (280, least));
    }
}
