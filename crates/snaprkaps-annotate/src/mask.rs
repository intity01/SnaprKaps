//! What happens outside the cropped shape: cut away (transparent), or kept and darkened so the
//! shape stands out (a spotlight). The choice is only stored in the document; the pixels under
//! it are never lost.

use snaprkaps_core::Cut;

use crate::image::Image;

/// How much of the light is left outside a spotlight, of 256.
const DIM_KEEP: u32 = 92;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mask {
    pub cut: Cut,
    /// Keep the whole picture and darken what is outside, instead of cutting it away.
    pub spotlight: bool,
}

/// Makes everything outside `cut` transparent, with a smooth edge.
pub fn cut_away(img: &mut Image, cut: Cut) {
    let width = img.width as usize;
    cut.for_each_outside(img.width, img.height, |x, y, inside| {
        let px = &mut img.data[(y as usize * width + x as usize) * 4..][..4];
        if inside <= 0.0 {
            // Nothing of a hidden pixel stays in the file.
            px.fill(0);
        } else {
            px[3] = (f32::from(px[3]) * inside).round() as u8;
        }
    });
}

/// Darkens everything outside `cut` placed on the rectangle `(x, y, w, h)` of `img`.
pub fn spotlight(img: &mut Image, (x, y, w, h): (u32, u32, u32, u32), cut: Cut) {
    let width = img.width as usize;
    let row = width * 4;
    for (line, data) in img.data.chunks_exact_mut(row).enumerate() {
        if (y as usize..(y + h) as usize).contains(&line) {
            darken(&mut data[..x as usize * 4], DIM_KEEP);
            darken(&mut data[(x + w) as usize * 4..], DIM_KEEP);
        } else {
            darken(data, DIM_KEEP);
        }
    }
    cut.for_each_outside(w, h, |cx, cy, inside| {
        let at = ((y + cy) as usize * width + (x + cx) as usize) * 4;
        let keep = DIM_KEEP + ((256 - DIM_KEEP) as f32 * inside) as u32;
        darken(&mut img.data[at..at + 4], keep);
    });
}

/// `picture` with its see-through parts on a grey chequerboard, the usual sign for them.
pub fn on_checks(mut picture: Image) -> Image {
    if picture.is_opaque() {
        return picture;
    }
    let width = picture.width as usize;
    let cell = (width / 60).clamp(6, 24);
    for (i, px) in picture.data.chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % width / cell, i / width / cell);
        let under = if (x + y) % 2 == 0 { 0x66 } else { 0x4C };
        let a = u32::from(px[3]);
        for c in &mut px[..3] {
            *c = ((u32::from(*c) * a + under * (255 - a) + 127) / 255) as u8;
        }
        px[3] = 255;
    }
    picture
}

fn darken(pixels: &mut [u8], keep: u32) {
    for px in pixels.chunks_exact_mut(4) {
        for c in &mut px[..3] {
            *c = ((u32::from(*c) * keep) >> 8) as u8;
        }
    }
}

#[cfg(test)]
#[path = "mask_tests.rs"]
mod tests;
