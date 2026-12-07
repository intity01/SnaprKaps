//! GDI primitives (palette re-exported from `palette`) for the recording bar.

use windows::core::HSTRING;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

pub(super) use super::palette::{
    ACCENT_HOVER, ACCENT_YELLOW, BG_HOVER, BG_SEGMENT, BG_SURFACE, BG_TRACK, GRIP_DOT, LINE_SUBTLE,
    STOP_FILL, STOP_HOVER, TEXT_DISABLED, TEXT_MUTED, TEXT_ON_ACCENT, TEXT_ON_STOP, TEXT_PRIMARY,
    TEXT_SECONDARY, WARN_CORAL,
};

pub(super) unsafe fn fill_round(hdc: HDC, r: RECT, color: u32, radius: i32) {
    // SAFETY: creates, draws with, and deletes solid brush + pen in place.
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        let pen = CreatePen(PS_SOLID, 1, COLORREF(color));
        let old_b = SelectObject(hdc, brush.into());
        let old_p = SelectObject(hdc, pen.into());
        let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
        SelectObject(hdc, old_p);
        SelectObject(hdc, old_b);
        let _ = DeleteObject(pen.into());
        let _ = DeleteObject(brush.into());
    }
}

pub(super) unsafe fn fill_solid(hdc: HDC, r: RECT, color: u32) {
    // SAFETY: creates, fills, and deletes solid GDI brush cleanly in one call.
    unsafe {
        let brush = CreateSolidBrush(COLORREF(color));
        FillRect(hdc, &r, brush);
        let _ = DeleteObject(brush.into());
    }
}

pub(super) unsafe fn stroke_round(hdc: HDC, r: RECT, width: i32, color: u32, radius: i32) {
    // SAFETY: draws rounded outline with temporary pen and cleans up GDI objects.
    unsafe {
        let pen = CreatePen(PS_SOLID, width, COLORREF(color));
        let (old_p, old_b) = (
            SelectObject(hdc, pen.into()),
            SelectObject(hdc, GetStockObject(NULL_BRUSH)),
        );
        let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        let _ = DeleteObject(pen.into());
    }
}

pub(super) unsafe fn measure_text(
    hdc: HDC,
    s: &str,
    px: i32,
    weight: i32,
    face_name: &str,
) -> (i32, i32) {
    let face = HSTRING::from(face_name);
    let mut r = RECT::default();
    // SAFETY: creates, measures, and deletes temporary font on live `hdc`.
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
        let mut w: Vec<u16> = s.encode_utf16().collect();
        DrawTextW(
            hdc,
            &mut w,
            &mut r,
            DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }
    (r.right - r.left, r.bottom - r.top)
}

pub(super) unsafe fn draw_text(
    hdc: HDC,
    s: &str,
    r: &mut RECT,
    px: i32,
    weight: i32,
    color: u32,
    face_name: &str,
) {
    let face = HSTRING::from(face_name);
    // SAFETY: creating, selecting, using, and deleting font cleanly within one call.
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
            DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX,
        );
        SelectObject(hdc, old);
        let _ = DeleteObject(font.into());
    }
}
