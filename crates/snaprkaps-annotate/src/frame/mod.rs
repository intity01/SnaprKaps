//! The frame around a capture: background, padding, rounded corners, soft shadow, aspect ratio
//! and an optional window bar. CPU only, so it is tested without a window.
//!
//! The style is [`FrameSettings`], the same value that is stored in `settings.toml`; nothing in
//! it is tied to still images. The look is an idea borrowed from screen-recording tools; all
//! code and colours here are SnaprKaps's own.

mod background;
mod card;
mod cutout;
mod source;
mod style;

#[cfg(test)]
mod cutout_tests;
#[cfg(test)]
mod preview_tests;
#[cfg(test)]
mod tests;

use crate::image::Image;

pub use source::{load_image, load_thumbnail, Framer};
pub use style::{
    FrameAspect, FrameBg, FrameSettings, DEFAULT_GRADIENT, DEFAULT_WALLPAPER_BLUR,
    GRADIENT_PRESETS, MAX_WALLPAPER_BLUR,
};

/// Height of the optional window bar above the picture.
pub const WINDOW_BAR: u32 = 28;

/// Where everything goes, in output pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    /// The card (window bar plus picture).
    pub card_x: u32,
    pub card_y: u32,
    pub card_width: u32,
    pub card_height: u32,
    /// Height of the window bar inside the card; 0 when it is off.
    pub bar: u32,
}

/// The output size for a `width` × `height` picture. A fixed aspect ratio only ever adds
/// background; the picture is never cut or stretched.
pub fn layout(width: u32, height: u32, style: &FrameSettings) -> Layout {
    let bar = if style.window_bar { WINDOW_BAR } else { 0 };
    let (card_width, card_height) = (width, height + bar);
    let mut out_w = card_width + style.padding * 2;
    let mut out_h = card_height + style.padding * 2;
    let ratio: Option<(u64, u64)> = match style.aspect {
        FrameAspect::Auto => None,
        FrameAspect::Ratio16x9 => Some((16, 9)),
        FrameAspect::Ratio1x1 => Some((1, 1)),
        FrameAspect::Ratio4x3 => Some((4, 3)),
    };
    if let Some((rw, rh)) = ratio {
        let (w, h) = (u64::from(out_w), u64::from(out_h));
        if w * rh < h * rw {
            out_w = (h * rw).div_ceil(rh) as u32;
        } else {
            out_h = (w * rh).div_ceil(rw) as u32;
        }
    }
    Layout {
        width: out_w,
        height: out_h,
        card_x: (out_w - card_width) / 2,
        card_y: (out_h - card_height) / 2,
        card_width,
        card_height,
        bar,
    }
}

/// Puts `picture` in the frame described by `style` (whether the frame is enabled is the
/// caller's decision). `wallpaper` is the user's image, already decoded, for an image
/// background; without it the default gradient is used.
pub fn render(picture: &Image, style: &FrameSettings, wallpaper: Option<&Image>) -> Image {
    let at = layout(picture.width, picture.height, style);
    let mut out = background::paint(
        at.width,
        at.height,
        &style.background,
        style.wallpaper_blur,
        picture,
        wallpaper,
    );
    if !picture.is_opaque() {
        cutout::paint(&mut out, &at, picture, style.shadow);
        return out;
    }
    card::shadow(&mut out, &at, style.corner_radius, style.shadow);
    card::paint(&mut out, &at, style.corner_radius, picture);
    out
}
