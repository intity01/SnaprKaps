//! The bar's symbols, drawn with Direct2D lines on an 18 × 18 grid: one colour, 1.5 px strokes,
//! no image files.

/// Line weight of every symbol at 96 DPI. 2 px reads solid on a dark bar; 1.5 px looked faint.
const STROKE: f32 = 2.0;

use snaprkaps_core::bar::BarIcon;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::{IDWriteTextFormat, DWRITE_MEASURING_MODE_NATURAL};
use windows_numerics::Vector2;

const GRID: f32 = 18.0;

struct Pen<'a> {
    dc: &'a ID2D1DeviceContext,
    brush: &'a ID2D1SolidColorBrush,
    left: f32,
    top: f32,
    scale: f32,
}

impl Pen<'_> {
    fn point(&self, x: f32, y: f32) -> Vector2 {
        Vector2 {
            X: self.left + x * self.scale,
            Y: self.top + y * self.scale,
        }
    }

    fn rect(&self, l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
        let (a, z) = (self.point(l, t), self.point(r, b));
        D2D_RECT_F {
            left: a.X,
            top: a.Y,
            right: z.X,
            bottom: z.Y,
        }
    }

    unsafe fn path(&self, points: &[(f32, f32)]) {
        for pair in points.windows(2) {
            let (a, b) = (
                self.point(pair[0].0, pair[0].1),
                self.point(pair[1].0, pair[1].1),
            );
            // SAFETY: inside BeginDraw/EndDraw on a live context and brush.
            unsafe {
                self.dc
                    .DrawLine(a, b, self.brush, STROKE * self.scale, None);
            }
        }
    }

    unsafe fn frame(&self, l: f32, t: f32, r: f32, b: f32) {
        let rr = D2D1_ROUNDED_RECT {
            rect: self.rect(l, t, r, b),
            radiusX: 1.5 * self.scale,
            radiusY: 1.5 * self.scale,
        };
        // SAFETY: inside BeginDraw/EndDraw on a live context and brush.
        unsafe {
            self.dc
                .DrawRoundedRectangle(&rr, self.brush, STROKE * self.scale, None);
        }
    }

    unsafe fn dot(&self, x: f32, y: f32, radius: f32) {
        let e = D2D1_ELLIPSE {
            point: self.point(x, y),
            radiusX: radius * self.scale,
            radiusY: radius * self.scale,
        };
        // SAFETY: inside BeginDraw/EndDraw on a live context and brush.
        unsafe { self.dc.FillEllipse(&e, self.brush) };
    }

    unsafe fn monitor(&self, l: f32, t: f32, r: f32, b: f32) {
        // SAFETY: same drawing state as the caller.
        unsafe {
            self.frame(l, t, r, b);
            let mid = (l + r) * 0.5;
            self.path(&[(mid, b), (mid, b + 3.0)]);
            self.path(&[(mid - 3.0, b + 3.0), (mid + 3.0, b + 3.0)]);
        }
    }
}

/// Draws `icon` centred in `cell`. `digit_format` writes the number inside a screen icon.
///
/// # Safety
/// Must be called between `BeginDraw` and `EndDraw` on `dc`.
pub unsafe fn draw(
    dc: &ID2D1DeviceContext,
    brush: &ID2D1SolidColorBrush,
    digit_format: &IDWriteTextFormat,
    cell: D2D_RECT_F,
    scale: f32,
    icon: BarIcon,
) {
    let side = GRID * scale;
    let p = Pen {
        dc,
        brush,
        left: ((cell.left + cell.right - side) * 0.5).round(),
        top: ((cell.top + cell.bottom - side) * 0.5).round(),
        scale,
    };
    // SAFETY: the caller guarantees an open drawing block.
    unsafe {
        match icon {
            BarIcon::Region => {
                // Crop-mark corners with a dash in the middle of each side.
                p.path(&[(2.0, 5.5), (2.0, 2.0), (5.5, 2.0)]);
                p.path(&[(12.5, 2.0), (16.0, 2.0), (16.0, 5.5)]);
                p.path(&[(16.0, 12.5), (16.0, 16.0), (12.5, 16.0)]);
                p.path(&[(5.5, 16.0), (2.0, 16.0), (2.0, 12.5)]);
                p.path(&[(8.0, 2.0), (10.0, 2.0)]);
                p.path(&[(8.0, 16.0), (10.0, 16.0)]);
                p.path(&[(2.0, 8.0), (2.0, 10.0)]);
                p.path(&[(16.0, 8.0), (16.0, 10.0)]);
            }
            BarIcon::Window => {
                p.frame(1.5, 3.0, 16.5, 15.0);
                p.path(&[(1.5, 6.5), (16.5, 6.5)]);
                p.dot(4.0, 4.8, 0.8);
                p.dot(6.5, 4.8, 0.8);
            }
            BarIcon::Fullscreen => {
                // Arrows pointing out to the four corners.
                for (cx, cy, dx, dy) in [
                    (2.0, 2.0, 1.0, 1.0),
                    (16.0, 2.0, -1.0, 1.0),
                    (16.0, 16.0, -1.0, -1.0),
                    (2.0, 16.0, 1.0, -1.0),
                ] {
                    p.path(&[(cx, cy + 4.0 * dy), (cx, cy), (cx + 4.0 * dx, cy)]);
                    p.path(&[(cx, cy), (cx + 4.5 * dx, cy + 4.5 * dy)]);
                }
            }
            BarIcon::Screen(n) => {
                p.monitor(1.0, 1.5, 17.0, 13.5);
                let text: Vec<u16> = n.to_string().encode_utf16().collect();
                dc.DrawText(
                    &text,
                    digit_format,
                    &p.rect(1.0, 1.5, 17.0, 13.5),
                    brush,
                    D2D1_DRAW_TEXT_OPTIONS_NONE,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
            }
            BarIcon::AllScreens => {
                p.path(&[
                    (5.0, 4.5),
                    (5.0, 1.5),
                    (17.0, 1.5),
                    (17.0, 10.0),
                    (14.5, 10.0),
                ]);
                p.monitor(1.0, 5.0, 12.5, 13.5);
            }
            BarIcon::ScreenMenu => {
                p.monitor(1.0, 1.5, 17.0, 13.5);
                p.path(&[(6.0, 6.0), (9.0, 9.0), (12.0, 6.0)]);
            }
            BarIcon::More => {
                for x in [3.5, 9.0, 14.5] {
                    p.dot(x, 9.0, 1.5);
                }
            }
            BarIcon::Close => {
                p.path(&[(4.5, 4.5), (13.5, 13.5)]);
                p.path(&[(13.5, 4.5), (4.5, 13.5)]);
            }
            BarIcon::Record => {
                let outer = D2D1_ELLIPSE {
                    point: p.point(9.0, 9.0),
                    radiusX: 6.5 * scale,
                    radiusY: 6.5 * scale,
                };
                dc.DrawEllipse(&outer, brush, STROKE * scale, None);
                p.dot(9.0, 9.0, 3.2);
            }
            BarIcon::Ocr => {
                // Corner scan frame + two text lines inside.
                p.path(&[(2.0, 5.5), (2.0, 2.0), (5.5, 2.0)]);
                p.path(&[(12.5, 2.0), (16.0, 2.0), (16.0, 5.5)]);
                p.path(&[(16.0, 12.5), (16.0, 16.0), (12.5, 16.0)]);
                p.path(&[(5.5, 16.0), (2.0, 16.0), (2.0, 12.5)]);
                p.path(&[(5.5, 7.2), (12.5, 7.2)]);
                p.path(&[(5.5, 10.8), (10.5, 10.8)]);
            }
            // App icons are bitmaps; `bar_draw` handles them.
            BarIcon::App => {}
        }
    }
}
