//! GIF timing and size helpers: exact frame delays on a fixed grid, and area-average downscaling.

/// Centisecond time of grid slot `slot`, rounded to the nearest centisecond.
fn slot_cs(slot: u64, fps: u32) -> u64 {
    let fps = u64::from(fps.max(1));
    (slot * 100 + fps / 2) / fps
}

/// Delay (centiseconds) of a GIF frame shown from slot `start` until slot `end`. Rounding is done
/// on the running total, so the remainder carries to the next frame instead of being lost:
/// 15 fps gives 7, 6, 7, 7, 6, ... and stays in step with real time.
pub fn gif_delay_cs(start: u64, end: u64, fps: u32) -> u16 {
    let cs = slot_cs(end, fps).saturating_sub(slot_cs(start, fps));
    cs.min(u64::from(u16::MAX)) as u16
}

/// One output pixel's share of the source pixels on one axis, in 1/65536 units: source pixels
/// `first..first + len`, weights at `weights[at..at + len]`.
#[derive(Clone, Copy)]
struct Tap {
    first: usize,
    at: usize,
    len: usize,
}

struct Axis {
    taps: Vec<Tap>,
    weights: Vec<u32>,
}

fn axis_taps(src: u32, dst: u32) -> Axis {
    let (src, dst) = (u64::from(src.max(1)), u64::from(dst.max(1)));
    let mut axis = Axis {
        taps: Vec::with_capacity(dst as usize),
        weights: Vec::new(),
    };
    for d in 0..dst {
        // Source span of output pixel `d` is [d*src/dst, (d+1)*src/dst), in units of 1/dst.
        let (lo, hi) = (d * src, (d + 1) * src);
        let (first, last) = (lo / dst, (hi - 1) / dst);
        let at = axis.weights.len();
        for s in first..=last {
            let cover = hi.min((s + 1) * dst) - lo.max(s * dst);
            axis.weights.push(((cover << 16) / src) as u32);
        }
        axis.taps.push(Tap {
            first: first as usize,
            at,
            len: (last - first + 1) as usize,
        });
    }
    axis
}

/// Shrinks BGRA pictures of one size to another by averaging the area each output pixel covers
/// (like ffmpeg's `area`), so text and thin lines stay readable instead of losing whole rows and
/// columns. Built once per size pair; each frame then only needs one source-width row of scratch.
pub struct AreaScaler {
    src: (usize, usize),
    dst: (usize, usize),
    xs: Axis,
    ys: Axis,
    row: Vec<u32>,
}

impl AreaScaler {
    pub fn new(sw: u32, sh: u32, dw: u32, dh: u32) -> Self {
        Self {
            src: (sw.max(1) as usize, sh.max(1) as usize),
            dst: (dw.max(1) as usize, dh.max(1) as usize),
            xs: axis_taps(sw, dw),
            ys: axis_taps(sh, dh),
            row: Vec::new(),
        }
    }

    /// True when built for these sizes.
    pub fn fits(&self, sw: u32, sh: u32, dw: u32, dh: u32) -> bool {
        self.src == (sw as usize, sh as usize) && self.dst == (dw as usize, dh as usize)
    }

    /// Shrink `src` (the source size) into `dst` (resized to the output size).
    pub fn run(&mut self, src: &[u8], dst: &mut Vec<u8>) {
        let ((sw, sh), (dw, dh)) = (self.src, self.dst);
        dst.resize(dw * dh * 4, 0);
        if src.len() < sw * sh * 4 {
            return;
        }
        self.row.resize(sw * 4, 0);
        for (y, ty) in self.ys.taps.iter().enumerate() {
            // Vertical pass into one row; exact in u32 (255 * 65536 fits, weights sum to 65536).
            self.row.fill(0);
            let wy = &self.ys.weights[ty.at..ty.at + ty.len];
            for (i, &w) in wy.iter().enumerate() {
                let line = &src[(ty.first + i) * sw * 4..(ty.first + i + 1) * sw * 4];
                for (acc, &p) in self.row.iter_mut().zip(line) {
                    *acc += u32::from(p) * w;
                }
            }
            // Keep 8 fraction bits so the horizontal pass stays in u32: 65280 * 65536 fits.
            for v in self.row.iter_mut() {
                *v >>= 8;
            }
            // Horizontal pass: 8 + 16 fraction bits, so round and drop 24 bits.
            let out = &mut dst[y * dw * 4..(y + 1) * dw * 4];
            for (px, tx) in out.chunks_exact_mut(4).zip(&self.xs.taps) {
                let wx = &self.xs.weights[tx.at..tx.at + tx.len];
                let cells = &self.row[tx.first * 4..(tx.first + tx.len) * 4];
                let mut acc = [0u32; 4];
                for (cell, &w) in cells.chunks_exact(4).zip(wx) {
                    for c in 0..4 {
                        acc[c] += cell[c] * w;
                    }
                }
                for c in 0..4 {
                    px[c] = ((acc[c] as u64 + (1 << 23)) >> 24).min(255) as u8;
                }
            }
        }
    }
}

/// One-off area shrink of a `sw`x`sh` BGRA picture to `dw`x`dh` (see [`AreaScaler`]).
#[cfg(test)]
pub fn downsample_area_bgra(src: &[u8], sw: u32, sh: u32, dw: u32, dh: u32, dst: &mut Vec<u8>) {
    AreaScaler::new(sw, sh, dw, dh).run(src, dst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gif_delay_keeps_real_time_at_15_fps() {
        let delays: Vec<u16> = (0..15).map(|n| gif_delay_cs(n, n + 1, 15)).collect();
        assert!(delays.iter().all(|&d| d == 6 || d == 7), "{delays:?}");
        // 15 frames last exactly one second.
        assert_eq!(delays.iter().map(|&d| u32::from(d)).sum::<u32>(), 100);
        assert_eq!(gif_delay_cs(0, 150, 15), 1000);
    }

    #[test]
    fn gif_delay_covers_skipped_and_still_slots() {
        // A frame held for 3 slots at 20 fps lasts 15 cs.
        assert_eq!(gif_delay_cs(4, 7, 20), 15);
        assert_eq!(gif_delay_cs(5, 5, 20), 0);
    }

    #[test]
    fn gif_downscale_averages_area_and_keeps_flat_colour() {
        // A 3x1 row to 2x1: each output pixel covers 1.5 source pixels.
        let src = [0, 0, 0, 255, 90, 90, 90, 255, 180, 180, 180, 255];
        let mut out = Vec::new();
        downsample_area_bgra(&src, 3, 1, 2, 1, &mut out);
        assert_eq!(out, vec![30, 30, 30, 255, 150, 150, 150, 255]);
        let flat = vec![77u8; 1920 * 4 * 3];
        downsample_area_bgra(&flat, 1920, 3, 1280, 2, &mut out);
        assert!(out.iter().all(|&v| v == 77));
    }

    #[test]
    fn gif_downscale_keeps_one_pixel_lines_visible() {
        // A 1-pixel black line on white, shrunk 3:2, must not vanish (nearest drops 1 row in 3).
        let (w, h) = (6u32, 6u32);
        let mut src = vec![255u8; (w * h * 4) as usize];
        for x in 0..w as usize {
            let i = (2 * w as usize + x) * 4;
            src[i..i + 3].copy_from_slice(&[0, 0, 0]);
        }
        let mut out = Vec::new();
        downsample_area_bgra(&src, w, h, 4, 4, &mut out);
        let darkest = out.chunks(4).map(|p| p[0]).min().unwrap_or(255);
        assert!(darkest < 160, "line lost: darkest {darkest}");
    }
}
