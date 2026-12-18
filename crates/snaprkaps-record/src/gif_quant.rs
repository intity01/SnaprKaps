//! Fast 5-bit RGB histogram median-cut color quantizer and delta bbox extractor for GIF89a.

const HIST_SIZE: usize = 32 * 32 * 32;
pub const TRANSPARENT_INDEX: u8 = 255;

pub struct GifPatch {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    pub palette: [[u8; 3]; 256],
    pub indices: Vec<u8>,
}

impl GifPatch {
    /// One see-through pixel: shows the picture before it a little longer.
    pub fn unchanged() -> Self {
        Self {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
            palette: [[0; 3]; 256],
            indices: vec![TRANSPARENT_INDEX],
        }
    }
}

#[derive(Clone, Copy)]
struct Entry {
    idx: u16,
    count: u32,
}

fn key5(r: u8, g: u8, b: u8) -> usize {
    (usize::from(r >> 3) << 10) | (usize::from(g >> 3) << 5) | usize::from(b >> 3)
}

fn changed_bbox(prev: Option<&[u8]>, curr: &[u8], w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let Some(prev) = prev else {
        return Some((0, 0, w, h));
    };
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0u32, 0u32);
    for y in 0..h {
        let row_off = (y * w) as usize * 4;
        for x in 0..w {
            let i = row_off + x as usize * 4;
            if (curr[i] ^ prev[i]) | (curr[i + 1] ^ prev[i + 1]) | (curr[i + 2] ^ prev[i + 2]) != 0
            {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    if max_x < min_x || max_y < min_y {
        return None;
    }
    Some((min_x, min_y, max_x - min_x + 1, max_y - min_y + 1))
}

/// `sums` holds the exact R, G, B totals of the pixels in each 5-bit bucket, so a palette entry is
/// the true average colour of what it covers (flat colours and greys stay exact instead of being
/// rounded to steps of 8).
fn median_cut(hist: &[u32; HIST_SIZE], sums: &[[u64; 3]], lut: &mut [u8]) -> [[u8; 3]; 256] {
    let mut entries: Vec<Entry> = hist
        .iter()
        .enumerate()
        .filter(|(_, &c)| c > 0)
        .map(|(k, &c)| Entry {
            idx: k as u16,
            count: c,
        })
        .collect();
    if entries.is_empty() {
        return [[0, 0, 0]; 256];
    }
    let mut boxes: Vec<std::ops::Range<usize>> = Vec::with_capacity(255);
    boxes.push(0..entries.len());
    while boxes.len() < 255 {
        let split_pos = boxes
            .iter()
            .enumerate()
            .filter(|(_, r)| r.len() > 1)
            .max_by_key(|(_, r)| box_score(&entries[(*r).clone()]))
            .map(|(i, _)| i);
        let Some(pos) = split_pos else { break };
        let range = boxes.swap_remove(pos);
        let slice = &mut entries[range.clone()];
        let shift = widest_axis(slice);
        slice.sort_unstable_by_key(|e| (e.idx >> shift) & 0x1F);
        let mid = range.start + (range.len() / 2).max(1);
        boxes.push(range.start..mid);
        boxes.push(mid..range.end);
    }

    let mut palette = [[0u8; 3]; 256];
    for (color_idx, range) in boxes.into_iter().take(255).enumerate() {
        let (mut sr, mut sg, mut sb, mut total) = (0u64, 0u64, 0u64, 0u64);
        for e in &entries[range] {
            let [r, g, b] = sums[e.idx as usize];
            sr += r;
            sg += g;
            sb += b;
            total += u64::from(e.count);
            lut[e.idx as usize] = color_idx as u8;
        }
        let d = total.max(1);
        let avg = |v: u64| ((v + d / 2) / d).min(255) as u8;
        palette[color_idx] = [avg(sr), avg(sg), avg(sb)];
    }
    palette
}

fn box_score(slice: &[Entry]) -> u64 {
    let shift = widest_axis(slice);
    let mut lo = 31u16;
    let mut hi = 0u16;
    let mut weight = 0u64;
    for e in slice {
        let v = (e.idx >> shift) & 0x1F;
        lo = lo.min(v);
        hi = hi.max(v);
        weight += u64::from(e.count);
    }
    u64::from(hi.saturating_sub(lo)) * weight
}

fn widest_axis(slice: &[Entry]) -> u8 {
    let span = |shift: u8| -> u16 {
        let (mut lo, mut hi) = (31u16, 0u16);
        for e in slice {
            let v = (e.idx >> shift) & 0x1F;
            lo = lo.min(v);
            hi = hi.max(v);
        }
        hi.saturating_sub(lo)
    };
    let (r, g, b) = (span(10), span(5), span(0));
    if r >= g && r >= b {
        10
    } else if g >= b {
        5
    } else {
        0
    }
}

/// Colour tables reused from frame to frame (about 1 MB), so a changed frame allocates nothing
/// but its own patch. `hist` and `sums` are all zero between calls.
pub struct QuantScratch {
    hist: Vec<u32>,
    sums: Vec<[u64; 3]>,
    lut: Vec<u8>,
}

impl Default for QuantScratch {
    fn default() -> Self {
        Self {
            hist: vec![0; HIST_SIZE],
            sums: vec![[0; 3]; HIST_SIZE],
            lut: vec![0; HIST_SIZE],
        }
    }
}

/// Builds an adaptive 255-color palette + transparent delta patch vs `prev`.
pub fn compute_patch(
    prev: Option<&[u8]>,
    curr: &[u8],
    w: u32,
    h: u32,
    scratch: &mut QuantScratch,
) -> Option<GifPatch> {
    let (bx, by, bw, bh) = changed_bbox(prev, curr, w, h)?;
    let QuantScratch { hist, sums, lut } = scratch;
    let row_px = w as usize;

    for y in by..by + bh {
        let base = y as usize * row_px * 4;
        for x in bx..bx + bw {
            let i = base + x as usize * 4;
            let changed = prev.is_none_or(|p| {
                (curr[i] ^ p[i]) | (curr[i + 1] ^ p[i + 1]) | (curr[i + 2] ^ p[i + 2]) != 0
            });
            if changed {
                let k = key5(curr[i + 2], curr[i + 1], curr[i]);
                hist[k] += 1;
                let sum = &mut sums[k];
                sum[0] += u64::from(curr[i + 2]);
                sum[1] += u64::from(curr[i + 1]);
                sum[2] += u64::from(curr[i]);
            }
        }
    }

    let hist_arr: &[u32; HIST_SIZE] = hist.as_slice().try_into().ok()?;
    let palette = median_cut(hist_arr, sums, lut);
    // Back to all zero for the next frame; only the colours seen were touched.
    for (count, sum) in hist.iter_mut().zip(sums.iter_mut()) {
        if *count != 0 {
            *count = 0;
            *sum = [0; 3];
        }
    }
    let mut indices = Vec::with_capacity(bw as usize * bh as usize);

    for y in by..by + bh {
        let base = y as usize * row_px * 4;
        for x in bx..bx + bw {
            let i = base + x as usize * 4;
            let same = prev.is_some_and(|p| {
                curr[i] == p[i] && curr[i + 1] == p[i + 1] && curr[i + 2] == p[i + 2]
            });
            if same {
                indices.push(TRANSPARENT_INDEX);
            } else {
                indices.push(lut[key5(curr[i + 2], curr[i + 1], curr[i])]);
            }
        }
    }

    Some(GifPatch {
        x: bx as u16,
        y: by as u16,
        w: bw as u16,
        h: bh as u16,
        palette,
        indices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gif_palette_keeps_exact_colours_of_flat_areas() {
        // Two greys 5 apart fall in different 8-wide buckets or the same one; either way each must
        // come back exactly, not rounded to the bucket centre.
        let (w, h) = (8u32, 2u32);
        let mut px = Vec::new();
        for i in 0..(w * h) {
            let g = if i < w { 117u8 } else { 122 };
            px.extend_from_slice(&[g, g, g, 255]);
        }
        let p = compute_patch(None, &px, w, h, &mut QuantScratch::default())
            .expect("first frame has a patch");
        let top = p.palette[p.indices[0] as usize];
        let bottom = p.palette[p.indices[(w * h - 1) as usize] as usize];
        assert_eq!(top, [117, 117, 117]);
        assert_eq!(bottom, [122, 122, 122]);
    }
}
