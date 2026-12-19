//! Blur and pixelate, applied in place to a tightly packed 4-byte-per-pixel buffer.
//!
//! Both only read pixels inside the region, so nothing outside leaks in, and both are strong
//! enough that text under them cannot be read back.

/// A region in whole pixels: `(x, y, w, h)`.
pub type Region = (u32, u32, u32, u32);

/// Block size for a region: at least 10 px, larger for large regions.
pub fn pixelate_block(r: Region) -> u32 {
    (r.2.min(r.3) / 8).max(10)
}

/// Blur radius for a region: at least 8 px, larger for large regions.
pub fn blur_radius(r: Region) -> u32 {
    (r.2.min(r.3) / 6).max(8)
}

/// Replaces every block of the region with its average colour.
pub fn pixelate(buf: &mut [u8], width: u32, r: Region, block: u32) {
    let (x0, y0, w, h) = r;
    let stride = width as usize * 4;
    let block = block.max(1);
    for by in (0..h).step_by(block as usize) {
        for bx in (0..w).step_by(block as usize) {
            let (bw, bh) = (block.min(w - bx), block.min(h - by));
            let mut sum = [0u64; 4];
            for y in 0..bh {
                let row = (y0 + by + y) as usize * stride;
                for x in 0..bw {
                    let i = row + (x0 + bx + x) as usize * 4;
                    for c in 0..4 {
                        sum[c] += buf[i + c] as u64;
                    }
                }
            }
            let n = (bw * bh) as u64;
            let avg = sum.map(|s| ((s + n / 2) / n) as u8);
            for y in 0..bh {
                let row = (y0 + by + y) as usize * stride;
                for x in 0..bw {
                    let i = row + (x0 + bx + x) as usize * 4;
                    buf[i..i + 4].copy_from_slice(&avg);
                }
            }
        }
    }
}

/// Three box-blur passes in each direction (close to a Gaussian), clamped at the region edges.
pub fn blur(buf: &mut [u8], width: u32, r: Region, radius: u32) {
    let (x0, y0, w, h) = r;
    let stride = width as usize * 4;
    let mut line = Vec::new();
    for _ in 0..3 {
        for y in 0..h {
            let start = (y0 + y) as usize * stride + x0 as usize * 4;
            box_line(
                &mut buf[start..start + w as usize * 4],
                4,
                w,
                radius,
                &mut line,
            );
        }
        for x in 0..w {
            let start = y0 as usize * stride + (x0 + x) as usize * 4;
            let end = start + (h as usize - 1) * stride + 4;
            box_line(&mut buf[start..end], stride, h, radius, &mut line);
        }
    }
}

/// Box blur of `n` pixels spaced `step` bytes apart, using `tmp` as scratch.
fn box_line(px: &mut [u8], step: usize, n: u32, radius: u32, tmp: &mut Vec<[u32; 4]>) {
    let n = n as usize;
    tmp.clear();
    tmp.extend((0..n).map(|i| {
        let p = &px[i * step..i * step + 4];
        [p[0] as u32, p[1] as u32, p[2] as u32, p[3] as u32]
    }));
    let r = radius as isize;
    let at = |i: isize| tmp[i.clamp(0, n as isize - 1) as usize];
    let mut sum = [0u32; 4];
    for i in -r..=r {
        let p = at(i);
        (0..4).for_each(|c| sum[c] += p[c]);
    }
    let count = (2 * r + 1) as u32;
    for i in 0..n {
        let out = &mut px[i * step..i * step + 4];
        (0..4).for_each(|c| out[c] = ((sum[c] + count / 2) / count) as u8);
        let (add, sub) = (at(i as isize + r + 1), at(i as isize - r));
        (0..4).for_each(|c| sum[c] = sum[c] + add[c] - sub[c]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1-pixel black/white stripes: the worst case for hiding detail.
    fn stripes(w: u32, h: u32) -> Vec<u8> {
        (0..w * h)
            .flat_map(|i| {
                let v = if (i % w) % 2 == 0 { 0 } else { 255 };
                [v, v, v, 255]
            })
            .collect()
    }

    #[test]
    fn pixelate_makes_each_block_one_colour_and_leaves_the_rest() {
        let (w, h) = (40, 30);
        let mut buf = stripes(w, h);
        let before = buf.clone();
        pixelate(&mut buf, w, (5, 5, 25, 20), 10);
        let px = |b: &[u8], x: u32, y: u32| b[((y * w + x) * 4) as usize];
        for y in 5..15 {
            for x in 5..15 {
                assert_eq!(px(&buf, x, y), px(&buf, 5, 5));
            }
        }
        assert!((126..=129).contains(&px(&buf, 5, 5)));
        assert_eq!(px(&buf, 4, 4), px(&before, 4, 4));
        assert_eq!(px(&buf, 30, 25), px(&before, 30, 25));
    }

    #[test]
    fn blur_flattens_fine_detail_and_stays_inside() {
        let (w, h) = (60, 40);
        let mut buf = stripes(w, h);
        let before = buf.clone();
        let r = (10, 10, 30, 20);
        blur(&mut buf, w, r, blur_radius(r));
        // Stripes alternate 0/255 between neighbours; after the blur no neighbouring pair
        // inside the region differs by more than a few levels, so the detail is gone.
        let px = |x: u32, y: u32| buf[((y * w + x) * 4) as usize] as i32;
        for y in 10..30 {
            for x in 10..39 {
                let d = (px(x, y) - px(x + 1, y)).abs();
                assert!(d <= 16, "({x},{y}) differs from its right neighbour by {d}");
            }
        }
        assert_eq!(buf[..10 * w as usize * 4], before[..10 * w as usize * 4]);
        assert_eq!(
            buf[((10 * w + 9) * 4) as usize],
            before[((10 * w + 9) * 4) as usize]
        );
    }

    #[test]
    fn strength_grows_with_the_region() {
        assert_eq!(pixelate_block((0, 0, 30, 20)), 10);
        assert_eq!(pixelate_block((0, 0, 400, 400)), 50);
        assert_eq!(blur_radius((0, 0, 20, 20)), 8);
        assert_eq!(blur_radius((0, 0, 600, 300)), 50);
    }
}
