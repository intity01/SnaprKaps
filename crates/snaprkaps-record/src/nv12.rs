//! Limited-range BGRA (top-down) -> NV12 converter for H.264 encoders. The loops are plain enough
//! for the compiler to turn into vector code.

/// How much red, green and blue go into brightness and the two colour values, in 1/256.
pub(crate) struct Matrix {
    y: [u32; 3],
    cb: [i32; 3],
    cr: [i32; 3],
}

impl Matrix {
    /// As `shaders/nv12.hlsl` takes it: rows of four.
    pub(crate) fn for_shader(&self) -> [[i32; 4]; 3] {
        [self.y.map(|v| v as i32), self.cb, self.cr].map(|[r, g, b]| [r, g, b, 0])
    }
}

const BT601: Matrix = Matrix {
    y: [66, 129, 25],
    cb: [-38, -74, 112],
    cr: [112, -94, -18],
};
const BT709: Matrix = Matrix {
    y: [47, 157, 16],
    cb: [-26, -86, 112],
    cr: [112, -102, -10],
};

/// The encoders leave out which colours the numbers stand for, so players go by the size of the
/// video: BT.709 for HD, BT.601 for anything smaller.
pub(crate) fn matrix_for(w: u32, h: u32) -> &'static Matrix {
    if is_hd(w, h) {
        &BT709
    } else {
        &BT601
    }
}

fn is_hd(w: u32, h: u32) -> bool {
    w >= 1280 || h > 576
}

/// Red, green and blue of one pixel.
fn rgb(px: &[u8; 4]) -> [u32; 3] {
    let v = u32::from_le_bytes(*px);
    [(v >> 16) & 0xFF, (v >> 8) & 0xFF, v & 0xFF]
}

/// `bytes` as whole groups of `N`, without copying (`as_chunks` of Rust 1.88). With the length of
/// a group known while compiling, the loops below run almost twice as fast as over `chunks_exact`.
fn groups<T, const N: usize>(items: &[T]) -> &[[T; N]] {
    // SAFETY: `[T; N]` is laid out as `N` times `T`, and `len / N` of them fit in `items`.
    unsafe { std::slice::from_raw_parts(items.as_ptr().cast(), items.len() / N) }
}

/// [`groups`] to write to.
fn groups_mut<T, const N: usize>(items: &mut [T]) -> &mut [[T; N]] {
    // SAFETY: as in `groups`; the only borrow of `items` moves into the result.
    unsafe { std::slice::from_raw_parts_mut(items.as_mut_ptr().cast(), items.len() / N) }
}

/// Converts top-down `bgra` (`w * h * 4` bytes, even `w` and `h`) into planar NV12 (`w * h * 3 / 2` bytes).
///
/// Colours as in [`matrix_for`].
pub fn bgra_to_nv12(bgra: &[u8], w: u32, h: u32, out: &mut Vec<u8>) {
    if is_hd(w, h) {
        convert(bgra, w, h, out, &BT709);
    } else {
        convert(bgra, w, h, out, &BT601);
    }
}

// Inlined so that each matrix gets its own loop with the numbers built in.
#[inline(always)]
fn convert(bgra: &[u8], w: u32, h: u32, out: &mut Vec<u8>, m: &Matrix) {
    let w = (w & !1) as usize;
    let h = (h & !1) as usize;
    out.resize(w * h * 3 / 2, 0);
    if w == 0 || h == 0 {
        return;
    }
    let pixels: &[[u8; 4]] = groups(bgra);
    let (y_plane, uv_plane) = out.split_at_mut(w * h);

    for (src, dst) in pixels.chunks_exact(w).zip(y_plane.chunks_exact_mut(w)) {
        for (px, y) in src.iter().zip(dst) {
            let [r, g, b] = rgb(px);
            *y = (((m.y[0] * r + m.y[1] * g + m.y[2] * b + 128) >> 8) + 16) as u8;
        }
    }

    // One pair of colour values for every 2 x 2 pixels, from the sum of the four.
    for (src, dst) in pixels.chunks_exact(w * 2).zip(uv_plane.chunks_exact_mut(w)) {
        let (upper, lower) = src.split_at(w);
        let blocks = groups::<_, 2>(upper).iter().zip(groups::<_, 2>(lower));
        for ((u, l), uv) in blocks.zip(groups_mut::<_, 2>(dst)) {
            let four = [rgb(&u[0]), rgb(&u[1]), rgb(&l[0]), rgb(&l[1])];
            let sum = |c: usize| (four[0][c] + four[1][c] + four[2][c] + four[3][c]) as i32;
            let (r, g, b) = (sum(0), sum(1), sum(2));
            // 128 and a half, in 1/1024.
            const MIDDLE: i32 = (128 << 10) + 512;
            uv[0] = ((m.cb[0] * r + m.cb[1] * g + m.cb[2] * b + MIDDLE) >> 10) as u8;
            uv[1] = ((m.cr[0] * r + m.cr[1] * g + m.cr[2] * b + MIDDLE) >> 10) as u8;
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

    #[test]
    fn converts_colours_the_way_players_read_them() {
        // Width, then red, green, blue, then Y, Cb, Cr of the standard in 8 bits.
        let cases = [
            (1280, [255u8, 0, 0], [63u8, 102, 240]),
            (1280, [0, 255, 0], [173, 42, 26]),
            (1280, [0, 0, 255], [32, 240, 118]),
            (640, [255, 0, 0], [81, 90, 240]),
            (640, [0, 255, 0], [145, 54, 34]),
            (640, [0, 0, 255], [41, 240, 110]),
        ];
        for (w, [r, g, b], want) in cases {
            let px = [b, g, r, 255].repeat(w * 2);
            let mut got = Vec::new();
            bgra_to_nv12(&px, w as u32, 2, &mut got);
            for (got, want) in [got[0], got[w * 2], got[w * 2 + 1]].into_iter().zip(want) {
                assert!(got.abs_diff(want) <= 1, "{w}: {got} is not {want}");
            }
        }
    }
}
