//! Anti-aliased SDF rounded border & circular handles for `RecFrameWin`.

use snaprkaps_core::Rect;

use super::frame_geom::HIT_BAND;

const BORDER_THICK: f32 = 1.5;
const HALO_THICK: f32 = 1.0;

#[inline]
fn cov(dist: f32) -> f32 {
    (0.5 - dist).clamp(0.0, 1.0)
}

#[inline]
fn sd_rounded_rect(px: f32, py: f32, left: f32, top: f32, right: f32, bottom: f32, r: f32) -> f32 {
    let cx = (left + right) * 0.5;
    let cy = (top + bottom) * 0.5;
    let hx = ((right - left) * 0.5 - r).max(0.0);
    let hy = ((bottom - top) * 0.5 - r).max(0.0);
    let qx = (px - cx).abs() - hx;
    let qy = (py - cy).abs() - hy;
    let out = (qx.max(0.0) * qx.max(0.0) + qy.max(0.0) * qy.max(0.0)).sqrt();
    let inside = qx.max(qy).min(0.0);
    out + inside - r
}

#[inline]
fn blend_over(dst: &mut [u8], b: u8, g: u8, r: u8, alpha: u8) {
    let sa = f32::from(alpha) / 255.0;
    let da = f32::from(dst[3]) / 255.0;
    let out_a = sa + da * (1.0 - sa);
    let pb = f32::from(b) * sa + f32::from(dst[0]) * (1.0 - sa);
    let pg = f32::from(g) * sa + f32::from(dst[1]) * (1.0 - sa);
    let pr = f32::from(r) * sa + f32::from(dst[2]) * (1.0 - sa);
    dst[0] = pb.round().clamp(0.0, 255.0) as u8;
    dst[1] = pg.round().clamp(0.0, 255.0) as u8;
    dst[2] = pr.round().clamp(0.0, 255.0) as u8;
    dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

pub(super) fn paint_frame_pixels(
    target: Rect,
    outer: Rect,
    color_bgr: u32,
    interactive: bool,
) -> Vec<u8> {
    let w = outer.width().max(1) as usize;
    let h = outer.height().max(1) as usize;
    let mut pixels = vec![0u8; w * h * 4];
    let left = (target.left - outer.left) as f32;
    let top = (target.top - outer.top) as f32;
    let right = (target.right - outer.left) as f32;
    let bottom = (target.bottom - outer.top) as f32;
    let (rw, rh) = ((right - left).max(1.0), (bottom - top).max(1.0));
    let radius = (if interactive { 6.0_f32 } else { 4.0_f32 })
        .min(rw * 0.25)
        .min(rh * 0.25);

    let (stroke_bgr, stroke_a, halo_a) = if interactive {
        // Setup border: a2 TEXT + dark outer hairline.
        (super::palette::FRAME_BORDER, 224.0_f32, 108.0_f32)
    } else {
        (color_bgr, 168.0_f32, 72.0_f32)
    };
    let sb = ((stroke_bgr >> 16) & 0xFF) as u8;
    let sg = ((stroke_bgr >> 8) & 0xFF) as u8;
    let sr = (stroke_bgr & 0xFF) as u8;

    let band = HIT_BAND.max(10) as usize;
    let x_inner_start = ((left as usize) + band).min(w);
    let x_inner_end = (right as usize).saturating_sub(band);
    let y_inner_start = ((top as usize) + band).min(h);
    let y_inner_end = (bottom as usize).saturating_sub(band);

    for y in 0..h {
        let py = y as f32 + 0.5;
        let in_y_mid = y >= y_inner_start && y < y_inner_end;
        let in_y_band = y < HIT_BAND as usize || y + HIT_BAND as usize >= h;
        for x in 0..w {
            if in_y_mid && x >= x_inner_start && x < x_inner_end {
                continue;
            }
            let px = x as f32 + 0.5;
            let d = sd_rounded_rect(px, py, left, top, right, bottom, radius);
            // Outer hairline sits just outside [0.0 .. HALO_THICK]; main stroke spans [-BORDER_THICK .. 0.0].
            let halo_cov = cov((d - HALO_THICK * 0.5).abs() - HALO_THICK * 0.5);
            let main_cov = cov((d + BORDER_THICK * 0.5).abs() - BORDER_THICK * 0.5);
            let i = (y * w + x) * 4;
            if halo_cov > 0.0 {
                let a = (halo_cov * halo_a).round() as u8;
                if a > 0 {
                    blend_over(&mut pixels[i..i + 4], 0x1B, 0x18, 0x18, a);
                }
            }
            if main_cov > 0.0 {
                let a = (main_cov * stroke_a).round() as u8;
                if a > 0 {
                    blend_over(&mut pixels[i..i + 4], sb, sg, sr, a);
                }
            }
            if interactive
                && pixels[i + 3] == 0
                && (in_y_band || x < HIT_BAND as usize || x + HIT_BAND as usize >= w)
            {
                // Invisible 1/255 alpha ring so Win32 hit-tests the 8px border band.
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
        (4.0_f32, 4.0_f32),
        (w as f32 * 0.5, 4.0),
        (w as f32 - 4.0, 4.0),
        (w as f32 - 4.0, h as f32 * 0.5),
        (w as f32 - 4.0, h as f32 - 4.0),
        (w as f32 * 0.5, h as f32 - 4.0),
        (4.0, h as f32 - 4.0),
        (4.0, h as f32 * 0.5),
    ];
    let outer_r = 4.6_f32;
    let inner_r = 3.2_f32;
    for (cx, cy) in pts {
        let min_y = ((cy - outer_r - 1.0).floor() as isize).max(0) as usize;
        let max_y = ((cy + outer_r + 1.0).ceil() as usize).min(h.saturating_sub(1));
        let min_x = ((cx - outer_r - 1.0).floor() as isize).max(0) as usize;
        let max_x = ((cx + outer_r + 1.0).ceil() as usize).min(w.saturating_sub(1));
        for y in min_y..=max_y {
            let dy = (y as f32 + 0.5) - cy;
            for x in min_x..=max_x {
                let dx = (x as f32 + 0.5) - cx;
                let dist = (dx * dx + dy * dy).sqrt();
                let ring_cov = cov(dist - outer_r);
                if ring_cov <= 0.0 {
                    continue;
                }
                let i = (y * w + x) * 4;
                let ring_a = (ring_cov * 235.0).round() as u8;
                blend_over(&mut pixels[i..i + 4], 0x1B, 0x18, 0x18, ring_a);
                let fill_cov = cov(dist - inner_r);
                if fill_cov > 0.0 {
                    let fill_a = (fill_cov * 255.0).round() as u8;
                    blend_over(&mut pixels[i..i + 4], 0x3C, 0xC9, 0xFF, fill_a);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_border_and_handles_have_antialiased_alpha_and_clear_interior() {
        let target = Rect::new(100, 100, 420, 300);
        let outer = Rect::new(95, 95, 425, 305);
        let px = paint_frame_pixels(target, outer, super::super::palette::FRAME_SETUP, true);
        let w = outer.width() as usize;
        let mut soft_alpha = 0usize;
        for alpha in px.iter().skip(3).step_by(4) {
            if *alpha > 1 && *alpha < 250 {
                soft_alpha += 1;
            }
        }
        assert!(soft_alpha > 20, "expected AA pixels on corners/handles");
        let mid_idx = ((100 * w) + 160) * 4;
        assert_eq!(px[mid_idx + 3], 0, "interior must stay transparent");
    }
}
