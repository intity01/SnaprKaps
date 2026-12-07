//! Audio level meters and device-list rows for the recording bar.

use windows::Win32::Foundation::{COLORREF, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;

use super::bar_gdi::*;
use super::bar_layout::{scale_px, BarButton};

/// A thin level line along the bottom of `r`; `level_milli` is 0..=1000 (square-root scaled so
/// speech reads clearly).
pub(super) unsafe fn draw_level_meter(hdc: HDC, dpi: u32, r: RECT, level_milli: u16) {
    let s = |v: i32| scale_px(v, dpi);
    let (left, right, top) = (r.left + s(6), r.right - s(6), r.bottom - s(2));
    let max_w = right - left;
    if max_w <= 0 {
        return;
    }
    // SAFETY: live DC inside `paint_bar`.
    unsafe {
        fill_solid(
            hdc,
            RECT {
                left,
                top,
                right,
                bottom: r.bottom,
            },
            LINE_SUBTLE,
        );
        let fill_w = meter_fill(level_milli, max_w, s(2));
        if fill_w > 0 {
            fill_solid(
                hdc,
                RECT {
                    left,
                    top,
                    right: left + fill_w,
                    bottom: r.bottom,
                },
                ACCENT_YELLOW,
            );
        }
    }
}

/// Filled width of a meter `max_w` wide: 0 for silence, at least `min_w` for any sound.
pub(super) fn meter_fill(level_milli: u16, max_w: i32, min_w: i32) -> i32 {
    if level_milli == 0 || max_w <= 0 {
        return 0;
    }
    let ratio = (f32::from(level_milli.min(1000)) / 1000.0).sqrt();
    ((max_w as f32 * ratio).round() as i32).clamp(min_w.min(max_w), max_w)
}

/// One device row: hover wash, left-aligned name, and a yellow tick on the current pick.
pub(super) unsafe fn draw_menu_item(
    hdc: HDC,
    dpi: u32,
    btn: &BarButton,
    selected: bool,
    hovered: bool,
) {
    let s = |v: i32| scale_px(v, dpi);
    let r = btn.rect;
    // SAFETY: live DC inside `paint_bar`; the pen is created, used and freed here.
    unsafe {
        if hovered {
            fill_round(hdc, r, BG_HOVER, s(4));
        }
        if selected {
            let (x, cy) = (r.left + s(9), (r.top + r.bottom) / 2);
            let pen = CreatePen(PS_SOLID, s(2), COLORREF(ACCENT_YELLOW));
            let old = SelectObject(hdc, pen.into());
            let pts = [
                POINT { x, y: cy },
                POINT {
                    x: x + s(3),
                    y: cy + s(3),
                },
                POINT {
                    x: x + s(9),
                    y: cy - s(4),
                },
            ];
            let _ = Polyline(hdc, &pts);
            SelectObject(hdc, old);
            let _ = DeleteObject(pen.into());
        }
        let (tw, _) = measure_text(hdc, &btn.label, s(12), 400, "Segoe UI");
        let left = r.left + s(28);
        let mut tr = RECT {
            left,
            top: r.top,
            right: (left + tw).min(r.right - s(6)),
            bottom: r.bottom,
        };
        let fg = if selected || hovered {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };
        draw_text(hdc, &btn.label, &mut tr, s(12), 400, fg, "Segoe UI");
    }
}

#[cfg(test)]
mod tests {
    use super::meter_fill;

    #[test]
    fn meter_is_empty_for_silence_and_full_at_peak() {
        assert_eq!(meter_fill(0, 100, 2), 0);
        assert_eq!(meter_fill(1, 100, 2), 3);
        assert_eq!(meter_fill(1000, 100, 2), 100);
        assert_eq!(meter_fill(5000, 100, 2), 100);
        assert_eq!(meter_fill(250, 100, 2), 50);
        assert_eq!(meter_fill(500, 0, 2), 0);
    }
}
