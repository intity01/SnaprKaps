//! Layered BGRA pixel rasterizer for `RecFrameWin` (hairline corners + interactive handles).

use snaprkaps_core::Rect;

use super::frame_geom::HIT_BAND;

const THICK: i32 = 2;

pub(super) fn paint_frame_pixels(
    target: Rect,
    outer: Rect,
    color_bgr: u32,
    interactive: bool,
) -> Vec<u8> {
    let w = outer.width().max(1) as usize;
    let h = outer.height().max(1) as usize;
    let b = (color_bgr >> 16) as u8;
    let g = (color_bgr >> 8) as u8;
    let r = color_bgr as u8;
    let mut pixels = vec![0u8; w * h * 4];
    let tick = 10usize.min(w / 3).min(h / 3);
    let lx0 = (target.left - outer.left).clamp(0, w as i32 - 1) as usize;
    let ly0 = (target.top - outer.top).clamp(0, h as i32 - 1) as usize;
    let lx1 = (target.right - 1 - outer.left).clamp(0, w as i32 - 1) as usize;
    let ly1 = (target.bottom - 1 - outer.top).clamp(0, h as i32 - 1) as usize;

    for y in 0..h {
        let on_y_hair = y == ly0 || y == ly1;
        let on_y_thick =
            (y >= ly0 && y < ly0 + THICK as usize) || (y + THICK as usize > ly1 && y <= ly1);
        let near_y_corner = y < ly0 + tick || y > ly1.saturating_sub(tick);
        let in_y_band = y < HIT_BAND as usize || y + HIT_BAND as usize >= h;
        for x in 0..w {
            let on_x_hair = x == lx0 || x == lx1;
            let on_x_thick =
                (x >= lx0 && x < lx0 + THICK as usize) || (x + THICK as usize > lx1 && x <= lx1);
            let near_x_corner = x < lx0 + tick || x > lx1.saturating_sub(tick);
            let in_bounds = x >= lx0 && x <= lx1 && y >= ly0 && y <= ly1;
            let on_corner =
                in_bounds && ((on_y_thick && near_x_corner) || (on_x_thick && near_y_corner));
            let on_hair = in_bounds && (on_x_hair || on_y_hair);
            let i = (y * w + x) * 4;
            let alpha = if on_corner {
                255u16
            } else if on_hair {
                165u16
            } else {
                0u16
            };
            if alpha > 0 {
                pixels[i] = ((u16::from(b) * alpha) / 255) as u8;
                pixels[i + 1] = ((u16::from(g) * alpha) / 255) as u8;
                pixels[i + 2] = ((u16::from(r) * alpha) / 255) as u8;
                pixels[i + 3] = alpha as u8;
            } else if interactive
                && (in_y_band || x < HIT_BAND as usize || x + HIT_BAND as usize >= w)
            {
                // Invisible 1/255 alpha ring so Win32 hit-tests only the 8px border band.
                pixels[i + 3] = 1;
            }
        }
    }
    if interactive {
        draw_handles(&mut pixels, w, h);
    }
    pixels
}

fn draw_handles(pixels: &mut [u8], w: usize, h: usize) {
    let pts = [
        (3usize, 3usize),
        (w / 2, 3),
        (w.saturating_sub(4), 3),
        (w.saturating_sub(4), h / 2),
        (w.saturating_sub(4), h.saturating_sub(4)),
        (w / 2, h.saturating_sub(4)),
        (3, h.saturating_sub(4)),
        (3, h / 2),
    ];
    for (cx, cy) in pts {
        for dy in -3isize..=3 {
            for dx in -3isize..=3 {
                let px = cx as isize + dx;
                let py = cy as isize + dy;
                if px < 0 || py < 0 || px >= w as isize || py >= h as isize {
                    continue;
                }
                let border = dx.abs() == 3 || dy.abs() == 3;
                let i = (py as usize * w + px as usize) * 4;
                let col = if border {
                    [0x1B, 0x18, 0x18, 0xFF]
                } else {
                    [0x3C, 0xC9, 0xFF, 0xFF]
                };
                pixels[i..i + 4].copy_from_slice(&col);
            }
        }
    }
}
