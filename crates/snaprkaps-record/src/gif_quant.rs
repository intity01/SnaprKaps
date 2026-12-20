//! Fast 5-bit RGB histogram median-cut color quantizer and delta bbox extractor for GIF89a.

const HIST_SIZE: usize = 32 * 32 * 32;
/// Bucket of a pixel that did not change; beyond every real one.
const UNCHANGED: u16 = u16::MAX;

pub struct GifPatch {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
    /// Up to 255 colours. The index after the last one means "see-through".
    pub palette: Vec<[u8; 3]>,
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
            palette: Vec::new(),
            indices: vec![0],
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

/// True when two pixels look the same; alpha does not count.
fn same_colour(a: &[u8], b: &[u8]) -> bool {
    a[..3] == b[..3]
}

/// The smallest area (x, y, width, height) that holds every changed pixel.
fn changed_bbox(
    prev: Option<&[u8]>,
    curr: &[u8],
    w: usize,
    h: usize,
) -> Option<(usize, usize, usize, usize)> {
    let Some(prev) = prev else {
        return Some((0, 0, w, h));
    };
    let (mut left, mut right) = (w, 0);
    let mut rows = None::<(usize, usize)>;
    for (y, (a, b)) in curr
        .chunks_exact(w * 4)
        .zip(prev.chunks_exact(w * 4))
        .enumerate()
    {
        // Comparing a whole row is many times faster than looking at its pixels.
        if a == b {
            continue;
        }
        let differs = |x: &usize| !same_colour(&a[x * 4..], &b[x * 4..]);
        let Some(first) = (0..w).find(differs) else {
            continue;
        };
        left = left.min(first);
        right = (right..w).rev().find(differs).map_or(right, |x| x + 1);
        rows = Some((rows.map_or(y, |r| r.0), y));
    }
    rows.map(|(top, bottom)| (left, top, right - left, bottom - top + 1))
}

/// `sums` holds the exact R, G, B totals of the pixels in each 5-bit bucket, so a palette entry is
/// the true average colour of what it covers (flat colours and greys stay exact instead of being
/// rounded to steps of 8).
fn median_cut(hist: &[u32; HIST_SIZE], sums: &[[u64; 3]], lut: &mut [u8]) -> Vec<[u8; 3]> {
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
        return Vec::new();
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

    let mut palette = Vec::with_capacity(boxes.len());
    for (color_idx, range) in boxes.into_iter().enumerate() {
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
        palette.push([avg(sr), avg(sg), avg(sb)]);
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
    /// Colour bucket of each pixel of the patch, or [`UNCHANGED`].
    buckets: Vec<u16>,
}

impl Default for QuantScratch {
    fn default() -> Self {
        Self {
            hist: vec![0; HIST_SIZE],
            sums: vec![[0; 3]; HIST_SIZE],
            lut: vec![0; HIST_SIZE],
            buckets: Vec::new(),
        }
    }
}

/// Builds an adaptive palette of up to 255 colours + transparent delta patch vs `prev`.
pub fn compute_patch(
    prev: Option<&[u8]>,
    curr: &[u8],
    w: u32,
    h: u32,
    scratch: &mut QuantScratch,
) -> Option<GifPatch> {
    let w = w as usize;
    let (bx, by, bw, bh) = changed_bbox(prev, curr, w, h as usize)?;
    let QuantScratch {
        hist,
        sums,
        lut,
        buckets,
    } = scratch;

    buckets.clear();
    buckets.reserve(bw * bh);
    for y in by..by + bh {
        let row = (y * w + bx) * 4..(y * w + bx + bw) * 4;
        let before = prev.map(|p| &p[row.clone()]);
        for (x, px) in curr[row].chunks_exact(4).enumerate() {
            if before.is_some_and(|p| same_colour(&p[x * 4..], px)) {
                buckets.push(UNCHANGED);
                continue;
            }
            let (b, g, r) = (px[0], px[1], px[2]);
            let k = key5(r, g, b);
            hist[k] += 1;
            for (sum, v) in sums[k].iter_mut().zip([r, g, b]) {
                *sum += u64::from(v);
            }
            buckets.push(k as u16);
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
    let see_through = palette.len() as u8;
    let index = |&k: &u16| lut.get(usize::from(k)).copied().unwrap_or(see_through);

    Some(GifPatch {
        x: bx as u16,
        y: by as u16,
        w: bw as u16,
        h: bh as u16,
        indices: buckets.iter().map(index).collect(),
        palette,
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
