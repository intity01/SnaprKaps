//! Aspect-preserving bilinear BGRA letterbox scaler for resized window capture frames.

const LETTERBOX_BGRA: [u8; 4] = [0x1B, 0x18, 0x18, 0xFF]; // #18181B quiet graphite

/// Where [`fit_bgra_letterbox`] puts a `src_w` x `src_h` picture in a `dst_w` x `dst_h` one:
/// the times it is made larger, and its left and top edges.
pub fn letterbox_place(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> (f64, f64, f64) {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 || (src_w, src_h) == (dst_w, dst_h) {
        return (1.0, 0.0, 0.0);
    }
    let (fit_w, _, off_x, off_y) = fit_box(src_w, src_h, dst_w, dst_h);
    (
        f64::from(fit_w) / f64::from(src_w),
        f64::from(off_x),
        f64::from(off_y),
    )
}

/// Size and top-left corner of the fitted picture.
fn fit_box(src_w: u32, src_h: u32, dst_w: u32, dst_h: u32) -> (u32, u32, u32, u32) {
    let scale = (f64::from(dst_w) / f64::from(src_w)).min(f64::from(dst_h) / f64::from(src_h));
    let fit_w = ((f64::from(src_w) * scale).round() as u32).clamp(1, dst_w);
    let fit_h = ((f64::from(src_h) * scale).round() as u32).clamp(1, dst_h);
    (fit_w, fit_h, (dst_w - fit_w) / 2, (dst_h - fit_h) / 2)
}

/// Scales `src` (`src_w x src_h`) into `dst` (`dst_w x dst_h`) preserving aspect ratio with letterboxing.
pub fn fit_bgra_letterbox(
    src: &[u8],
    src_w: u32,
    src_h: u32,
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
) {
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 {
        return;
    }
    let src_need = src_w as usize * src_h as usize * 4;
    let dst_need = dst_w as usize * dst_h as usize * 4;
    if src.len() < src_need || dst.len() < dst_need {
        return;
    }
    if src_w == dst_w && src_h == dst_h {
        dst[..src_need].copy_from_slice(&src[..src_need]);
        return;
    }

    for px in dst[..dst_need].chunks_exact_mut(4) {
        px.copy_from_slice(&LETTERBOX_BGRA);
    }

    let (fit_w, fit_h, off_x, off_y) = fit_box(src_w, src_h, dst_w, dst_h);

    let mut x_lut = Vec::with_capacity(fit_w as usize);
    let x_step = if fit_w > 1 && src_w > 1 {
        ((u64::from(src_w - 1) << 16) / u64::from(fit_w - 1)) as u32
    } else {
        0
    };
    let mut fx = 0u32;
    for _ in 0..fit_w {
        let x0 = (fx >> 16).min(src_w - 1) as usize;
        let x1 = (x0 + 1).min(src_w as usize - 1);
        let wx = fx & 0xFFFF;
        x_lut.push((x0, x1, wx));
        fx = fx.saturating_add(x_step);
    }

    let y_step = if fit_h > 1 && src_h > 1 {
        ((u64::from(src_h - 1) << 16) / u64::from(fit_h - 1)) as u32
    } else {
        0
    };
    let src_stride = src_w as usize * 4;
    let dst_stride = dst_w as usize * 4;
    let mut fy = 0u32;
    for dy in 0..fit_h {
        let y0 = (fy >> 16).min(src_h - 1) as usize;
        let y1 = (y0 + 1).min(src_h as usize - 1);
        let wy = fy & 0xFFFF;
        let iwy = 65536 - wy;
        let row0 = &src[y0 * src_stride..(y0 + 1) * src_stride];
        let row1 = &src[y1 * src_stride..(y1 + 1) * src_stride];
        let dst_row_off = (off_y + dy) as usize * dst_stride + off_x as usize * 4;
        let dst_row = &mut dst[dst_row_off..dst_row_off + fit_w as usize * 4];

        for (dx, &(x0, x1, wx)) in x_lut.iter().enumerate() {
            let iwx = 65536 - wx;
            let w00 = (u64::from(iwx) * u64::from(iwy)) >> 16;
            let w10 = (u64::from(wx) * u64::from(iwy)) >> 16;
            let w01 = (u64::from(iwx) * u64::from(wy)) >> 16;
            let w11 = 65536u64.saturating_sub(w00 + w10 + w01);

            let (o0, o1, d) = (x0 * 4, x1 * 4, dx * 4);
            for c in 0..3 {
                let v = u64::from(row0[o0 + c]) * w00
                    + u64::from(row0[o1 + c]) * w10
                    + u64::from(row1[o0 + c]) * w01
                    + u64::from(row1[o1 + c]) * w11;
                dst_row[d + c] = ((v + 32768) >> 16).min(255) as u8;
            }
            dst_row[d + 3] = 255;
        }
        fy = fy.saturating_add(y_step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px_at(buf: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * w as usize + x as usize) * 4;
        [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
    }

    #[test]
    fn exact_match_copies_verbatim() {
        let src = vec![
            10, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255, 1, 2, 3, 255,
        ];
        let mut dst = vec![0u8; src.len()];
        fit_bgra_letterbox(&src, 2, 2, &mut dst, 2, 2);
        assert_eq!(dst, src);
    }

    #[test]
    fn wider_source_adds_top_and_bottom_letterbox_bars() {
        let src = vec![200u8; 8 * 4 * 4];
        let mut dst = vec![0u8; 4 * 4 * 4];
        fit_bgra_letterbox(&src, 8, 4, &mut dst, 4, 4);
        assert_eq!(px_at(&dst, 4, 0, 0), LETTERBOX_BGRA);
        assert_eq!(px_at(&dst, 4, 0, 3), LETTERBOX_BGRA);
        assert_eq!(px_at(&dst, 4, 2, 1), [200, 200, 200, 255]);
        assert_eq!(px_at(&dst, 4, 2, 2), [200, 200, 200, 255]);
    }

    #[test]
    fn taller_source_adds_left_and_right_pillarbox_bars() {
        let src = vec![120u8; 4 * 8 * 4];
        let mut dst = vec![0u8; 4 * 4 * 4];
        fit_bgra_letterbox(&src, 4, 8, &mut dst, 4, 4);
        assert_eq!(px_at(&dst, 4, 0, 2), LETTERBOX_BGRA);
        assert_eq!(px_at(&dst, 4, 3, 2), LETTERBOX_BGRA);
        assert_eq!(px_at(&dst, 4, 1, 2), [120, 120, 120, 255]);
        assert_eq!(px_at(&dst, 4, 2, 2), [120, 120, 120, 255]);
    }

    #[test]
    fn upscale_and_guards_handle_solid_and_empty_inputs() {
        let src = [10, 80, 210, 100].repeat(4);
        let mut dst = vec![0u8; 6 * 6 * 4];
        fit_bgra_letterbox(&src, 2, 2, &mut dst, 6, 6);
        assert_eq!(px_at(&dst, 6, 3, 3), [10, 80, 210, 255]);

        let mut tiny = [99u8; 4];
        fit_bgra_letterbox(&[], 0, 2, &mut tiny, 1, 1);
        assert_eq!(tiny, [99u8; 4]);
    }
}
