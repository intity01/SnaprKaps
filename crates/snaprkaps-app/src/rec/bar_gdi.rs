//! GDI primitives and quiet graphite-yellow palette constants for the recording bar.

use windows::core::HSTRING;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::*;

// COLORREF is 0x00BB_GGRR.
pub(super) const BG_SURFACE: u32 = 0x001B_1818; // #18181B
pub(super) const BG_TRACK: u32 = 0x0026_2121; // #212126
pub(super) const BG_SEGMENT: u32 = 0x003A_3232; // #32323A
pub(super) const BG_HOVER: u32 = 0x0036_2E2E;
pub(super) const LINE_SUBTLE: u32 = 0x0035_2D2D; // #2D2D35
pub(super) const ACCENT_YELLOW: u32 = 0x003C_C9FF; // #FFC93C
pub(super) const ACCENT_HOVER: u32 = 0x0052_D4FF;
pub(super) const STOP_CRIMSON: u32 = 0x0042_3EDC; // #DC3E42
pub(super) const STOP_HOVER: u32 = 0x0052_4EEA;
pub(super) const TEXT_PRIMARY: u32 = 0x00F6_F4F4; // #F4F4F6
pub(super) const TEXT_SECONDARY: u32 = 0x00AA_A1A1; // #A1A1AA
pub(super) const TEXT_MUTED: u32 = 0x0077_6E6E; // #6E6E77
pub(super) const TEXT_DISABLED: u32 = 0x005B_5252; // #52525B
pub(super) const WARN_CORAL: u32 = 0x0066_7AFF; // #FF7A66 (a2 ERROR)
pub(super) const TEXT_ON_ACCENT: u32 = 0x001B_1818;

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
