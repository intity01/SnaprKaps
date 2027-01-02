//! A picture cut to a shape on top of the background: it has no card, so its own outline
//! throws the shadow and the background shows around it.

use super::Layout;
use crate::effects;
use crate::image::Image;

/// The shadow is made this much smaller, which is much faster and looks the same.
const SHRINK: u32 = 4;
/// Blur radius in shrunk pixels, and how far below the shape the shadow falls.
const SOFT: u32 = 5;
const DROP: u32 = 14;

/// Where the picture goes: the middle of the card, whose window bar is left out.
fn origin(at: &Layout) -> (u32, u32) {
    (at.card_x, at.card_y + at.bar / 2)
}

pub fn paint(out: &mut Image, at: &Layout, picture: &Image, strength: f32) {
    if strength > 0.0 {
        shadow(out, at, picture, strength.min(1.0));
    }
    let (left, top) = origin(at);
    let row = picture.width as usize * 4;
    for (y, line) in picture.data.chunks_exact(row).enumerate() {
        let start = ((top as usize + y) * out.width as usize + left as usize) * 4;
        let target = &mut out.data[start..start + row];
        for (under, over) in target.chunks_exact_mut(4).zip(line.chunks_exact(4)) {
            let a = u32::from(over[3]);
            for (u, o) in under[..3].iter_mut().zip(over) {
                *u = ((u32::from(*o) * a + u32::from(*u) * (255 - a) + 127) / 255) as u8;
            }
        }
    }
}

/// Darkens the background with a blurred copy of the picture's outline.
fn shadow(out: &mut Image, at: &Layout, picture: &Image, strength: f32) {
    let (w, h) = (out.width.div_ceil(SHRINK), out.height.div_ceil(SHRINK));
    let (left, top) = origin(at);
    let mut soft = vec![0u8; (w * h) as usize * 4];
    for y in 0..h {
        for x in 0..w {
            let px = (x * SHRINK + SHRINK / 2).checked_sub(left);
            let py = (y * SHRINK + SHRINK / 2).checked_sub(top + DROP);
            if let (Some(px), Some(py)) = (px, py) {
                if px < picture.width && py < picture.height {
                    soft[(y * w + x) as usize * 4] = picture.pixel(px, py)[3];
                }
            }
        }
    }
    effects::blur(&mut soft, w, (0, 0, w, h), SOFT);
    let cell = |x: u32, y: u32| f32::from(soft[(y.min(h - 1) * w + x.min(w - 1)) as usize * 4]);
    let place = |v: u32| {
        let t = ((v as f32 + 0.5) / SHRINK as f32 - 0.5).max(0.0);
        (t as u32, t.fract())
    };
    let width = out.width as usize;
    for (i, px) in out.data.chunks_exact_mut(4).enumerate() {
        let ((x, fx), (y, fy)) = (place((i % width) as u32), place((i / width) as u32));
        let upper = cell(x, y) * (1.0 - fx) + cell(x + 1, y) * fx;
        let lower = cell(x, y + 1) * (1.0 - fx) + cell(x + 1, y + 1) * fx;
        let dark = (upper * (1.0 - fy) + lower * fy) / 255.0;
        let keep = 256 - (strength * dark * 256.0) as u32;
        for c in &mut px[..3] {
            *c = ((u32::from(*c) * keep) >> 8) as u8;
        }
    }
}
