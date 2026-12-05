//! Pure BT.601 limited-range BGRA (top-down) -> NV12 converter for H.264 encoders.

/// Converts top-down `bgra` (`w * h * 4` bytes, even `w` and `h`) into planar NV12 (`w * h * 3 / 2` bytes).
pub fn bgra_to_nv12(bgra: &[u8], w: u32, h: u32, out: &mut Vec<u8>) {
    let w = (w & !1) as usize;
    let h = (h & !1) as usize;
    let y_len = w * h;
    let total = y_len + y_len / 2;
    out.resize(total, 0);
    let (y_plane, uv_plane) = out.split_at_mut(y_len);
    let row_bytes = w * 4;

    for row in 0..h {
        let src = &bgra[row * row_bytes..(row + 1) * row_bytes];
        let y_row = &mut y_plane[row * w..(row + 1) * w];
        for (col, y_out) in y_row.iter_mut().enumerate().take(w) {
            let p = col * 4;
            let (b, g, r) = (src[p] as i32, src[p + 1] as i32, src[p + 2] as i32);
            *y_out = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16).clamp(16, 235) as u8;
        }
    }

    for pair_row in 0..(h / 2) {
        let r0 = &bgra[(pair_row * 2) * row_bytes..(pair_row * 2 + 1) * row_bytes];
        let r1 = &bgra[(pair_row * 2 + 1) * row_bytes..(pair_row * 2 + 2) * row_bytes];
        let uv_row = &mut uv_plane[pair_row * w..(pair_row + 1) * w];
        for pair_col in 0..(w / 2) {
            let c0 = pair_col * 8;
            let c1 = c0 + 4;
            let b = (r0[c0] as i32 + r0[c1] as i32 + r1[c0] as i32 + r1[c1] as i32 + 2) >> 2;
            let g =
                (r0[c0 + 1] as i32 + r0[c1 + 1] as i32 + r1[c0 + 1] as i32 + r1[c1 + 1] as i32 + 2)
                    >> 2;
            let r =
                (r0[c0 + 2] as i32 + r0[c1 + 2] as i32 + r1[c0 + 2] as i32 + r1[c1 + 2] as i32 + 2)
                    >> 2;
            let u = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128).clamp(16, 240) as u8;
            let v = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128).clamp(16, 240) as u8;
            uv_row[pair_col * 2] = u;
            uv_row[pair_col * 2 + 1] = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::bgra_to_nv12;

    #[test]
    fn converts_black_and_white_accurately() {
        let (w, h) = (4, 4);
        let black = vec![0u8; (w * h * 4) as usize];
        let mut nv12 = Vec::new();
        bgra_to_nv12(&black, w, h, &mut nv12);
        assert_eq!(nv12.len(), (w * h * 3 / 2) as usize);
        assert!(nv12[..16].iter().all(|&y| y == 16));
        assert!(nv12[16..].iter().all(|&uv| uv == 128));

        let white = vec![255u8; (w * h * 4) as usize];
        bgra_to_nv12(&white, w, h, &mut nv12);
        assert!(nv12[..16].iter().all(|&y| y == 235));
        assert!(nv12[16..].iter().all(|&uv| (127..=129).contains(&uv)));
    }
}
