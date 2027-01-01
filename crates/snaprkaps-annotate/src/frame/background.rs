//! What lies behind the card: a colour, a built-in gradient, the user's image or the capture
//! itself, blurred.

use std::borrow::Cow;

use super::{FrameBg, DEFAULT_GRADIENT, GRADIENT_PRESETS};
use crate::effects;
use crate::image::Image;

/// The blurred background is made from a copy of the capture this many times smaller.
const BLUR_SHRINK: u32 = 16;
/// How bright the blurred background is, out of 256, so the card stands out.
const BLUR_LIGHT: u32 = 150;

pub fn paint(
    width: u32,
    height: u32,
    bg: &FrameBg,
    wallpaper_blur: u32,
    picture: &Image,
    wallpaper: Option<&Image>,
) -> Image {
    match bg {
        FrameBg::Solid(rgba) => solid(width, height, *rgba),
        FrameBg::Gradient(id) => gradient(width, height, id),
        FrameBg::Wallpaper | FrameBg::Image(_) => match wallpaper {
            Some(image) => cover_maybe_blurred(width, height, image, wallpaper_blur),
            None => gradient(width, height, DEFAULT_GRADIENT),
        },
        FrameBg::Blur => blurred(width, height, picture),
    }
}

/// A see-through colour is laid over the default gradient's first colour.
fn solid(width: u32, height: u32, [r, g, b, a]: [u8; 4]) -> Image {
    let (under, _) = endpoints(DEFAULT_GRADIENT);
    let mix = |top: u8, base: u8| {
        ((u32::from(top) * u32::from(a) + u32::from(base) * (255 - u32::from(a)) + 127) / 255) as u8
    };
    let bgra = [mix(b, under[2]), mix(g, under[1]), mix(r, under[0]), 255];
    Image::filled(width, height, bgra)
}

/// `(start, end)` RGB of a preset; an unknown name gives the default preset.
pub(super) fn endpoints(id: &str) -> ([u8; 3], [u8; 3]) {
    let preset = GRADIENT_PRESETS
        .iter()
        .find(|p| p.0 == id)
        .or_else(|| GRADIENT_PRESETS.iter().find(|p| p.0 == DEFAULT_GRADIENT));
    let rgb = |hex: &str| {
        let part = |i: usize| {
            hex.get(i..i + 2)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
                .unwrap_or(0)
        };
        [part(1), part(3), part(5)]
    };
    preset.map_or(([30, 36, 48], [16, 20, 27]), |p| (rgb(p.1), rgb(p.2)))
}

/// A diagonal gradient from the top left, with a little ordered dither: the presets are dark
/// and close together, so plain rounding would show bands.
fn gradient(width: u32, height: u32, id: &str) -> Image {
    const BAYER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    const STEPS: usize = 1024;
    let (a, b) = endpoints(id);
    // 16 times the 8-bit value, in B G R order.
    let table: Vec<[i32; 3]> = (0..=STEPS)
        .map(|i| {
            [2, 1, 0].map(|c| {
                let (from, to) = (i32::from(a[c]), i32::from(b[c]));
                from * 16 + (to - from) * 16 * i as i32 / STEPS as i32
            })
        })
        .collect();
    let half = |at: u32, len: u32| at as usize * (STEPS / 2) / (len.max(2) - 1) as usize;
    let across: Vec<usize> = (0..width).map(|x| half(x, width)).collect();
    let mut data = vec![255u8; width as usize * height as usize * 4];
    for (y, row) in data.chunks_exact_mut(width as usize * 4).enumerate() {
        let down = half(y as u32, height);
        let dither = BAYER[y % 4];
        for (x, px) in row.chunks_exact_mut(4).enumerate() {
            let value = table[(across[x] + down).min(STEPS)];
            for c in 0..3 {
                px[c] = ((value[c] + dither[x % 4]) >> 4).clamp(0, 255) as u8;
            }
        }
    }
    Image {
        width,
        height,
        data,
    }
}

/// Scales `source` to fill the whole area without stretching, cutting what overhangs.
fn cover(width: u32, height: u32, source: &Image) -> Image {
    let scale = (width as f32 / source.width as f32).max(height as f32 / source.height as f32);
    // A strongly shrunk picture is averaged first, so it does not shimmer.
    let mut small = None;
    let (mut src, mut scale) = (source, scale);
    if scale < 0.5 {
        let factor = (1.0 / scale).floor() as u32;
        src = small.insert(shrink(source, factor));
        scale = (width as f32 / src.width as f32).max(height as f32 / src.height as f32);
    }
    sample(width, height, src, scale)
}

/// Covers the target area and optionally applies a soft, fast box blur to background photos.
fn cover_maybe_blurred(width: u32, height: u32, source: &Image, blur_px: u32) -> Image {
    let covered = cover(width, height, source);
    if blur_px == 0 || covered.width < 4 || covered.height < 4 {
        return covered;
    }
    let shrink_factor = if blur_px >= 12 && covered.width >= 640 && covered.height >= 640 {
        4
    } else {
        2
    };
    let mut small = shrink(&covered, shrink_factor);
    let radius = blur_px.div_ceil(shrink_factor).max(1);
    let region = (0, 0, small.width, small.height);
    effects::blur(&mut small.data, small.width, region, radius);
    let scale = (width as f32 / small.width as f32).max(height as f32 / small.height as f32);
    sample(width, height, &small, scale)
}

/// Downscales oversized wallpaper images so memory and render times stay bounded.
pub(super) fn cap_size(image: Image, max_dim: u32) -> Image {
    let longest = image.width.max(image.height);
    if max_dim == 0 || longest <= max_dim {
        return image;
    }
    let factor = longest.div_ceil(max_dim);
    shrink(&image, factor)
}

/// Bilinear sampling of `src` at `scale`, centred, in 8-bit fixed point.
fn sample(width: u32, height: u32, src: &Image, scale: f32) -> Image {
    let axis = |len: u32, src_len: u32| -> Vec<(usize, usize, u32)> {
        let offset = (src_len as f32 - len as f32 / scale) * 0.5;
        (0..len)
            .map(|i| {
                let at = (offset + (i as f32 + 0.5) / scale - 0.5).clamp(0.0, (src_len - 1) as f32);
                let first = at as usize;
                let second = (first + 1).min(src_len as usize - 1);
                (first, second, ((at - first as f32) * 256.0) as u32)
            })
            .collect()
    };
    let (xs, ys) = (axis(width, src.width), axis(height, src.height));
    let stride = src.width as usize * 4;
    let mut data = vec![255u8; width as usize * height as usize * 4];
    for (row, &(y0, y1, fy)) in data.chunks_exact_mut(width as usize * 4).zip(&ys) {
        let top = &src.data[y0 * stride..y0 * stride + stride];
        let bottom = &src.data[y1 * stride..y1 * stride + stride];
        for (px, &(x0, x1, fx)) in row.chunks_exact_mut(4).zip(&xs) {
            for c in 0..3 {
                let mix = |line: &[u8]| {
                    u32::from(line[x0 * 4 + c]) * (256 - fx) + u32::from(line[x1 * 4 + c]) * fx
                };
                px[c] = ((mix(top) * (256 - fy) + mix(bottom) * fy + (1 << 15)) >> 16) as u8;
            }
        }
    }
    Image {
        width,
        height,
        data,
    }
}

/// Averages `factor` × `factor` blocks.
fn shrink(source: &Image, factor: u32) -> Image {
    let factor = factor.clamp(1, source.width.min(source.height));
    let (w, h) = (source.width / factor, source.height / factor);
    let stride = source.width as usize * 4;
    let mut data = Vec::with_capacity(w as usize * h as usize * 4);
    for y in 0..h {
        let mut sums = vec![[0u32; 3]; w as usize];
        for dy in 0..factor {
            let start = (y * factor + dy) as usize * stride;
            let line = &source.data[start..start + (w * factor) as usize * 4];
            for (sum, block) in sums.iter_mut().zip(line.chunks_exact(factor as usize * 4)) {
                for px in block.chunks_exact(4) {
                    for c in 0..3 {
                        sum[c] += u32::from(px[c]);
                    }
                }
            }
        }
        let n = factor * factor;
        for sum in sums {
            let [b, g, r] = sum.map(|s| ((s + n / 2) / n) as u8);
            data.extend_from_slice(&[b, g, r, 255]);
        }
    }
    Image {
        width: w,
        height: h,
        data,
    }
}

/// The picture with its see-through parts in its own average colour: they are stored black, and
/// would darken the blur around a circle.
fn without_holes(picture: &Image) -> Cow<'_, Image> {
    if picture.is_opaque() {
        return Cow::Borrowed(picture);
    }
    let (mut sum, mut seen) = ([0u64; 3], 0u64);
    for px in picture.data.chunks_exact(4) {
        let a = u64::from(px[3]);
        seen += a;
        for (s, c) in sum.iter_mut().zip(px) {
            *s += u64::from(*c) * a;
        }
    }
    let [b, g, r] = sum.map(|s| (s / seen.max(1)) as u8);
    let mut filled = picture.clone();
    for px in filled.data.chunks_exact_mut(4).filter(|px| px[3] == 0) {
        px.copy_from_slice(&[b, g, r, 255]);
    }
    Cow::Owned(filled)
}

/// The capture itself, made small, blurred, dimmed and stretched back over the whole area.
fn blurred(width: u32, height: u32, picture: &Image) -> Image {
    let mut small = shrink(&without_holes(picture), BLUR_SHRINK);
    let region = (0, 0, small.width, small.height);
    let radius = (small.width.min(small.height) / 12).max(2);
    effects::blur(&mut small.data, small.width, region, radius);
    for px in small.data.chunks_exact_mut(4) {
        for channel in &mut px[..3] {
            *channel = ((u32::from(*channel) * BLUR_LIGHT) >> 8) as u8;
        }
    }
    let scale = (width as f32 / small.width as f32).max(height as f32 / small.height as f32);
    sample(width, height, &small, scale)
}
