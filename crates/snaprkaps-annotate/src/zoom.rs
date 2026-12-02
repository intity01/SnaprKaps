//! Zoom and pan of the canvas: which image point is shown where, at what scale.
//!
//! Everything is in physical screen pixels (the editor converts to egui points), so at 100%
//! one image pixel is one screen pixel and the image's top-left corner sits on a whole pixel.

use crate::shape::{Pt, RectF};

/// Smallest and largest zoom, in screen pixels per image pixel.
pub const MIN: f32 = 0.1;
pub const MAX: f32 = 8.0;
/// Zoom levels the + / − buttons and keys step through.
pub const LEVELS: [f32; 17] = [
    0.1, 0.125, 0.167, 0.25, 0.333, 0.5, 0.667, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0,
];
/// Zoom factor for one notch of Ctrl+wheel.
pub const NOTCH: f32 = 1.25;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zoom {
    /// Screen pixels per image pixel.
    pub scale: f32,
    /// The image point shown at the viewport's centre.
    pub center: Pt,
    /// Fit the viewport (never above 100%) and follow its size, until the user zooms or pans.
    pub fit: bool,
    img: (f32, f32),
}

impl Zoom {
    /// Fitted to the viewport: 100% when the image fits, smaller when it does not.
    pub fn new(img: (u32, u32)) -> Self {
        let img = (img.0.max(1) as f32, img.1.max(1) as f32);
        Self {
            scale: 1.0,
            center: Pt::new(img.0 / 2.0, img.1 / 2.0),
            fit: true,
            img,
        }
    }

    /// Scale at which the whole image fits `view`, never above 100%.
    pub fn fit_scale(&self, view: RectF) -> f32 {
        (view.width() / self.img.0)
            .min(view.height() / self.img.1)
            .clamp(MIN, 1.0)
    }

    /// Call once per frame with the current viewport: applies fit and keeps the image in view.
    pub fn layout(&mut self, view: RectF) {
        if self.fit {
            self.scale = self.fit_scale(view);
            self.center = Pt::new(self.img.0 / 2.0, self.img.1 / 2.0);
        }
        self.clamp(view);
    }

    /// A centred axis when the image is smaller than the view; otherwise no empty margin.
    fn clamp(&mut self, view: RectF) {
        let axis = |c: f32, img: f32, v: f32| {
            let half = v / (2.0 * self.scale);
            if img * self.scale <= v {
                img / 2.0
            } else {
                c.clamp(half, img - half)
            }
        };
        self.center = Pt::new(
            axis(self.center.x, self.img.0, view.width()),
            axis(self.center.y, self.img.1, view.height()),
        );
    }

    fn view_center(view: RectF) -> Pt {
        Pt::new(
            (view.min.x + view.max.x) / 2.0,
            (view.min.y + view.max.y) / 2.0,
        )
    }

    /// Screen position of the image's top-left corner, on a whole pixel.
    pub fn origin(&self, view: RectF) -> Pt {
        let c = Self::view_center(view);
        Pt::new(
            (c.x - self.center.x * self.scale).round(),
            (c.y - self.center.y * self.scale).round(),
        )
    }

    pub fn to_screen(&self, view: RectF, p: Pt) -> Pt {
        let o = self.origin(view);
        Pt::new(o.x + p.x * self.scale, o.y + p.y * self.scale)
    }

    pub fn to_image(&self, view: RectF, s: Pt) -> Pt {
        let o = self.origin(view);
        Pt::new((s.x - o.x) / self.scale, (s.y - o.y) / self.scale)
    }

    /// Sets the scale, keeping the image point under `anchor` (screen) where it is.
    pub fn zoom_to(&mut self, view: RectF, anchor: Pt, scale: f32) {
        let p = self.to_image(view, anchor);
        let c = Self::view_center(view);
        self.scale = scale.clamp(MIN, MAX);
        self.center = Pt::new(
            p.x - (anchor.x - c.x) / self.scale,
            p.y - (anchor.y - c.y) / self.scale,
        );
        self.fit = false;
        self.clamp(view);
    }

    /// Ctrl+wheel: `notches` up zooms in. Passing 100% stops there, so it is easy to hit.
    pub fn wheel(&mut self, view: RectF, anchor: Pt, notches: f32) {
        let old = self.scale;
        let mut new = (old * NOTCH.powf(notches)).clamp(MIN, MAX);
        if (old - 1.0) * (new - 1.0) < 0.0 {
            new = 1.0;
        }
        self.zoom_to(view, anchor, new);
    }

    /// The next zoom level up or down from the current scale, about the viewport's centre.
    pub fn step(&mut self, view: RectF, up: bool) {
        let s = self.scale;
        let next = if up {
            LEVELS.iter().copied().find(|l| *l > s * 1.001)
        } else {
            LEVELS.iter().rev().copied().find(|l| *l < s * 0.999)
        };
        let next = next.unwrap_or(if up { MAX } else { MIN });
        self.zoom_to(view, Self::view_center(view), next);
    }

    /// Ctrl+1: one image pixel per screen pixel, about the viewport's centre.
    pub fn actual(&mut self, view: RectF) {
        self.zoom_to(view, Self::view_center(view), 1.0);
    }

    /// Ctrl+0: back to fitting the viewport.
    pub fn fit(&mut self, view: RectF) {
        self.fit = true;
        self.layout(view);
    }

    /// Moves the image by `(dx, dy)` screen pixels (a drag moves it with the pointer).
    pub fn pan(&mut self, view: RectF, dx: f32, dy: f32) {
        let before = self.center;
        self.center = Pt::new(
            self.center.x - dx / self.scale,
            self.center.y - dy / self.scale,
        );
        self.clamp(view);
        if self.center != before {
            self.fit = false;
        }
    }

    /// The zoom as a whole percentage.
    pub fn percent(&self) -> u32 {
        (self.scale * 100.0).round() as u32
    }
}

#[cfg(test)]
#[path = "zoom_tests.rs"]
mod tests;
