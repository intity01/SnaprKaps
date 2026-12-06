//! Crisp monoline GDI vector icons on an 18x18 grid for the floating recording bar.

use windows::Win32::Foundation::{COLORREF, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;

use super::bar_cmd::BarIcon;
use super::bar_layout::scale_px;

unsafe fn line(hdc: HDC, a: (i32, i32), b: (i32, i32)) {
    // SAFETY: live DC with active pen selected by caller.
    unsafe {
        let _ = MoveToEx(hdc, a.0, a.1, None);
        let _ = LineTo(hdc, b.0, b.1);
    }
}

unsafe fn poly(hdc: HDC, pts: &[POINT]) {
    for pair in pts.windows(2) {
        // SAFETY: live DC with active pen selected by caller.
        unsafe { line(hdc, (pair[0].x, pair[0].y), (pair[1].x, pair[1].y)) };
    }
}

/// Draws `icon` centered inside `r` at `dpi` using `color` (`COLORREF` BGR).
///
/// # Safety
/// Must be called inside active painting on `hdc`.
pub(super) unsafe fn draw_icon(hdc: HDC, r: RECT, dpi: u32, icon: BarIcon, color: u32) {
    let side = scale_px(16, dpi).max(10) as f32;
    let ox = (r.left + r.right) as f32 * 0.5 - side * 0.5;
    let oy = (r.top + r.bottom) as f32 * 0.5 - side * 0.5;
    let p = |gx: f32, gy: f32| POINT {
        x: (ox + (gx / 18.0) * side).round() as i32,
        y: (oy + (gy / 18.0) * side).round() as i32,
    };
    let pt = |gx: f32, gy: f32| {
        let q = p(gx, gy);
        (q.x, q.y)
    };
    let thick = ((dpi.max(96) as f32 / 96.0) * 1.5).round().max(1.0) as i32;

    // SAFETY: creates temporary pen/brush objects and restores DC state before returning.
    unsafe {
        let pen = CreatePen(PS_SOLID, thick, COLORREF(color));
        let brush = CreateSolidBrush(COLORREF(color));
        let old_p = SelectObject(hdc, pen.into());
        let old_b = SelectObject(hdc, GetStockObject(NULL_BRUSH));

        match icon {
            BarIcon::Speaker => {
                poly(
                    hdc,
                    &[
                        p(2.5, 6.8),
                        p(5.5, 6.8),
                        p(9.5, 3.2),
                        p(9.5, 14.8),
                        p(5.5, 11.2),
                        p(2.5, 11.2),
                        p(2.5, 6.8),
                    ],
                );
                poly(hdc, &[p(12.0, 6.5), p(13.2, 9.0), p(12.0, 11.5)]);
                poly(hdc, &[p(14.3, 4.5), p(16.0, 9.0), p(14.3, 13.5)]);
            }
            BarIcon::Mic | BarIcon::MicOff => {
                let cap_tl = p(6.8, 2.2);
                let cap_br = p(11.2, 10.2);
                let _ = RoundRect(
                    hdc,
                    cap_tl.x,
                    cap_tl.y,
                    cap_br.x,
                    cap_br.y,
                    scale_px(4, dpi),
                    scale_px(4, dpi),
                );
                poly(
                    hdc,
                    &[
                        p(4.4, 8.2),
                        p(5.0, 11.2),
                        p(7.2, 12.6),
                        p(10.8, 12.6),
                        p(13.0, 11.2),
                        p(13.6, 8.2),
                    ],
                );
                line(hdc, pt(9.0, 12.6), pt(9.0, 15.6));
                line(hdc, pt(6.2, 15.6), pt(11.8, 15.6));
                if icon == BarIcon::MicOff {
                    line(hdc, pt(3.2, 3.0), pt(14.8, 15.0));
                }
            }
            BarIcon::Close => {
                line(hdc, pt(4.6, 4.6), pt(13.4, 13.4));
                line(hdc, pt(13.4, 4.6), pt(4.6, 13.4));
            }
            BarIcon::Pen => {
                poly(
                    hdc,
                    &[
                        p(3.5, 14.5),
                        p(4.2, 11.2),
                        p(12.5, 2.9),
                        p(15.1, 5.5),
                        p(6.8, 13.8),
                        p(3.5, 14.5),
                    ],
                );
            }
            BarIcon::Arrow => {
                line(hdc, pt(4.0, 14.0), pt(14.0, 4.0));
                poly(hdc, &[p(7.5, 4.0), p(14.0, 4.0), p(14.0, 10.5)]);
            }
            BarIcon::Rect => {
                let tl = p(3.0, 4.0);
                let br = p(15.0, 14.0);
                let rad = scale_px(2, dpi);
                let _ = RoundRect(hdc, tl.x, tl.y, br.x, br.y, rad, rad);
            }
            BarIcon::Laser => {
                let c_tl = p(6.2, 6.2);
                let c_br = p(11.8, 11.8);
                let _ = Ellipse(hdc, c_tl.x, c_tl.y, c_br.x, c_br.y);
                line(hdc, pt(9.0, 2.0), pt(9.0, 4.5));
                line(hdc, pt(9.0, 13.5), pt(9.0, 16.0));
                line(hdc, pt(2.0, 9.0), pt(4.5, 9.0));
                line(hdc, pt(13.5, 9.0), pt(16.0, 9.0));
            }
            BarIcon::Pause => {
                SelectObject(hdc, brush.into());
                let (l1, r1) = (p(4.8, 3.6), p(7.6, 14.4));
                let (l2, r2) = (p(10.4, 3.6), p(13.2, 14.4));
                let _ = Rectangle(hdc, l1.x, l1.y, r1.x, r1.y);
                let _ = Rectangle(hdc, l2.x, l2.y, r2.x, r2.y);
            }
            BarIcon::Play => {
                SelectObject(hdc, brush.into());
                let _ = Polygon(hdc, &[p(5.2, 3.6), p(14.2, 9.0), p(5.2, 14.4)]);
            }
            BarIcon::Stop => {
                SelectObject(hdc, brush.into());
                let (tl, br) = (p(4.5, 4.5), p(13.5, 13.5));
                let rad = scale_px(2, dpi);
                let _ = RoundRect(hdc, tl.x, tl.y, br.x, br.y, rad, rad);
            }
            BarIcon::Undo => {
                poly(
                    hdc,
                    &[
                        p(4.0, 7.5),
                        p(8.5, 5.2),
                        p(12.8, 6.5),
                        p(14.2, 10.2),
                        p(12.2, 13.8),
                        p(7.5, 14.2),
                    ],
                );
                poly(hdc, &[p(4.2, 3.8), p(3.8, 7.8), p(7.8, 8.2)]);
            }
            BarIcon::Trash => {
                line(hdc, pt(3.2, 5.0), pt(14.8, 5.0));
                poly(hdc, &[p(6.8, 5.0), p(6.8, 3.0), p(11.2, 3.0), p(11.2, 5.0)]);
                poly(
                    hdc,
                    &[p(4.8, 5.0), p(5.8, 15.0), p(12.2, 15.0), p(13.2, 5.0)],
                );
                line(hdc, pt(7.8, 7.5), pt(8.0, 12.6));
                line(hdc, pt(10.2, 7.5), pt(10.0, 12.6));
            }
        }

        SelectObject(hdc, old_b);
        SelectObject(hdc, old_p);
        let _ = DeleteObject(brush.into());
        let _ = DeleteObject(pen.into());
    }
}
