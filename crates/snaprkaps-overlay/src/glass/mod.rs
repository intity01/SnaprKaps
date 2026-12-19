//! The glass look, drawn with Direct2D: plates, icons and controls that the capture bar and the
//! recording bar share. Sizes are logical pixels; a [`Painter`] carries the monitor's scaling.

mod backdrop;
mod controls;
mod kit;
mod motion;
mod painter;
mod pictures;
mod plate;
mod shadow;

pub use backdrop::Backdrop;
pub use controls::{tip_width, Tone};
pub use kit::{Align, Face, Kit};
pub use motion::Tween;
pub use painter::Painter;
pub use pictures::{digit, picture};
pub use shadow::Shadow;

use windows::Win32::Graphics::Direct2D::Common::{D2D1_COLOR_F, D2D_RECT_F};
use windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT;

/// A box in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Area {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn centre(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// The same box with every side moved inwards by `d` (outwards when negative).
    pub fn inset(&self, d: f32) -> Self {
        Self::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }

    /// A `w` x `h` box in the middle of this one.
    pub fn middle(&self, w: f32, h: f32) -> Self {
        let (cx, cy) = self.centre();
        Self::new(cx - w / 2.0, cy - h / 2.0, w, h)
    }

    pub fn contains(&self, (x, y): (f32, f32)) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    pub(crate) fn rect(&self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.w,
            bottom: self.y + self.h,
        }
    }

    pub(crate) fn rounded(&self, radius: f32) -> D2D1_ROUNDED_RECT {
        let r = radius.min(self.w / 2.0).min(self.h / 2.0).max(0.0);
        D2D1_ROUNDED_RECT {
            rect: self.rect(),
            radiusX: r,
            radiusY: r,
        }
    }
}

pub(crate) fn color([r, g, b, a]: snaprkaps_core::glass::Rgba) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

#[cfg(any(test, feature = "bench"))]
pub mod bench;
#[cfg(test)]
mod tests;
