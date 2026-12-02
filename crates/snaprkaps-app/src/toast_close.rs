//! The close button a toast shows in its top-right corner while the pointer is on it.

use snaprkaps_core::a2;
use windows::Win32::Foundation::{COLORREF, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;

/// Side of the button and its distance from the toast's edges, in logical pixels.
const SIDE: i32 = 24;
const INSET: i32 = 4;
/// The smallest toast, in logical pixels: the button covers at most a quarter of it, so a
/// click on the rest still opens the capture.
pub const MIN_TOAST: i32 = 56;

/// Where the button is, in client pixels of a toast `width` wide.
pub fn rect(width: i32, dpi: u32) -> RECT {
    let s = |v: i32| v * dpi as i32 / 96;
    let right = width - s(INSET);
    RECT {
        left: right - s(SIDE),
        top: s(INSET),
        right,
        bottom: s(INSET) + s(SIDE),
    }
}

pub fn contains(r: RECT, p: POINT) -> bool {
    (r.left..r.right).contains(&p.x) && (r.top..r.bottom).contains(&p.y)
}

fn colour([r, g, b]: a2::Rgb) -> COLORREF {
    COLORREF(u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16)
}

/// Draws the button in `r`; `pointed` marks it as the thing a click will hit.
pub fn paint(hdc: HDC, r: RECT, dpi: u32, pointed: bool) {
    let s = |v: i32| v * dpi as i32 / 96;
    let fill = if pointed { a2::ACTIVE } else { a2::PLATE };
    let arm = s(5);
    let (cx, cy) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    // SAFETY: GDI objects created, selected, restored and deleted within this call.
    unsafe {
        let brush = CreateSolidBrush(colour(fill));
        let edge = CreatePen(PS_SOLID, 1, colour(a2::CONTROL_LINE));
        let old_brush = SelectObject(hdc, brush.into());
        let old_pen = SelectObject(hdc, edge.into());
        let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, s(8), s(8));
        let cross = CreatePen(PS_SOLID, s(2).max(1), colour(a2::TEXT));
        SelectObject(hdc, cross.into());
        for (from, to) in [(-arm, arm), (arm, -arm)] {
            let _ = MoveToEx(hdc, cx + from, cy - arm, None);
            let _ = LineTo(hdc, cx + to, cy + arm);
        }
        SelectObject(hdc, old_pen);
        SelectObject(hdc, old_brush);
        let _ = DeleteObject(cross.into());
        let _ = DeleteObject(edge.into());
        let _ = DeleteObject(brush.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_sits_inside_the_top_right_corner_at_every_scaling() {
        for dpi in [96, 120, 144, 192] {
            let smallest = MIN_TOAST * dpi as i32 / 96;
            let r = rect(smallest, dpi);
            assert!(r.left >= 0 && r.top >= 0, "{dpi}");
            assert!(r.right < smallest && r.bottom < smallest, "{dpi}");
            // The middle of the smallest toast still opens the capture.
            let middle = POINT {
                x: smallest / 2,
                y: smallest * 3 / 4,
            };
            assert!(!contains(r, middle), "{dpi}");
        }
    }

    #[test]
    fn hits_are_inside_the_button_only() {
        let r = rect(280, 96);
        assert!(contains(
            r,
            POINT {
                x: r.left,
                y: r.top
            }
        ));
        assert!(!contains(
            r,
            POINT {
                x: r.right,
                y: r.top
            }
        ));
        assert!(!contains(
            r,
            POINT {
                x: r.left,
                y: r.bottom
            }
        ));
        assert!(!contains(r, POINT { x: 10, y: 10 }));
    }
}
