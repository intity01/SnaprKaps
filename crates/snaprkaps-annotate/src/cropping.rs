//! The crop's choices in the editor: its outline, the ratio it is held to, the spotlight and
//! quarter turns. Every one is a single undo step.

use snaprkaps_core::{Cut, Ratio};

use crate::handles::{self, Handle};
use crate::shape::{Pt, RectF};
use crate::tool::Editor;

/// Whole pixels, so that a locked crop is exactly as wide as it says.
fn whole((w, h): (f32, f32)) -> (f32, f32) {
    (w.floor(), h.floor())
}

impl Editor {
    /// The ratio a crop drag is held to now.
    pub fn crop_ratio(&self) -> Ratio {
        self.doc.mask.cut.ratio(self.ratio)
    }

    /// The rectangle the crop's handles are on: a shape without a crop is cut from the whole
    /// picture.
    pub fn crop_frame(&self) -> Option<RectF> {
        let (w, h) = (self.doc.width as f32, self.doc.height as f32);
        let all = RectF::from_points(Pt::new(0.0, 0.0), Pt::new(w, h));
        let shaped = self.doc.mask.cut != Cut::Rect;
        self.doc.crop.or(shaped.then_some(all))
    }

    /// Cuts the crop to `cut`; choosing a circle squares it.
    pub fn set_cut(&mut self, cut: Cut) {
        if self.doc.mask.cut == cut {
            return;
        }
        self.record();
        self.doc.mask.cut = cut;
        self.refit_crop();
        self.changed();
    }

    /// Holds the crop to `ratio`. A circle given another ratio becomes an ellipse.
    pub fn set_ratio(&mut self, ratio: Ratio) {
        if self.crop_ratio() == ratio {
            return;
        }
        if ratio == Ratio::Free && self.doc.mask.cut != Cut::Circle {
            // Letting go changes nothing in the picture, so there is nothing to undo.
            self.ratio = ratio;
            return;
        }
        self.record();
        self.ratio = ratio;
        if self.doc.mask.cut == Cut::Circle && ratio != Ratio::Square {
            self.doc.mask.cut = Cut::Ellipse;
        }
        self.refit_crop();
        self.changed();
    }

    /// Keeps the whole picture and darkens what is outside the crop, or goes back to cutting.
    /// With nothing cropped yet the light starts on the middle of the picture.
    pub fn set_spotlight(&mut self, on: bool) {
        if self.doc.mask.spotlight == on {
            return;
        }
        self.record();
        self.doc.mask.spotlight = on;
        if on && self.doc.crop.is_none() {
            let (w, h) = (self.doc.width as f32, self.doc.height as f32);
            self.doc.crop = Some(RectF::from_points(
                Pt::new((w * 0.25).round(), (h * 0.25).round()),
                Pt::new((w * 0.75).round(), (h * 0.75).round()),
            ));
            self.refit_crop();
        }
        self.changed();
    }

    /// Turns the picture a quarter turn, with everything on it.
    pub fn turn(&mut self, clockwise: bool) {
        self.drag = None;
        self.record();
        self.doc.turn(if clockwise { 1 } else { 3 });
        if self.ratio == Ratio::Wide {
            // The crop is 9:16 now; the next drag is free.
            self.ratio = Ratio::Free;
        }
        self.changed();
    }

    /// Shrinks the crop (or the whole picture) around its centre to the ratio in force.
    fn refit_crop(&mut self) {
        let ratio = self.crop_ratio();
        if ratio == Ratio::Free {
            return;
        }
        let (x, y, w, h) = self.doc.focus_rect();
        let (w, h) = (w as f32, h as f32);
        // Asking for no more than the room gives the largest size inside it.
        let (nw, nh) = whole(ratio.fit(w, h, (w, h)));
        let min = Pt::new(
            x as f32 + ((w - nw) / 2.0).floor(),
            y as f32 + ((h - nh) / 2.0).floor(),
        );
        self.doc.crop = Some(RectF {
            min,
            max: min.offset(nw, nh),
        });
    }

    /// The crop dragged out from `start` to `now`, held to the ratio and inside the picture.
    pub(crate) fn dragged_crop(&self, start: Pt, now: Pt) -> RectF {
        let ratio = self.crop_ratio();
        if ratio == Ratio::Free {
            return RectF::from_points(start, now);
        }
        let start = self.inside(start);
        let start = Pt::new(start.x.round(), start.y.round());
        let (dx, dy) = (now.x - start.x, now.y - start.y);
        let room = (self.room_x(start.x, dx), self.room_y(start.y, dy));
        let (w, h) = whole(ratio.fit(dx.abs(), dy.abs(), room));
        RectF::from_points(start, start.offset(w.copysign(dx), h.copysign(dy)))
    }

    /// `original` with handle `h` dragged to `p`, held to the ratio and inside the picture.
    pub(crate) fn resized_crop(&self, original: RectF, h: Handle, p: Pt) -> RectF {
        let (sx, sy) = h.sides();
        let ratio = self.crop_ratio();
        if ratio == Ratio::Free || (sx, sy) == (0, 0) {
            return handles::drag_rect(original, h, p);
        }
        let side = |s: i8, min: f32, max: f32| if s < 0 { max } else { min };
        if sx != 0 && sy != 0 {
            let anchor = Pt::new(
                side(sx, original.min.x, original.max.x),
                side(sy, original.min.y, original.max.y),
            );
            return self.dragged_crop(anchor, p);
        }
        // An edge: the opposite edge stays, the crop grows evenly around its middle line.
        let middle = Pt::new(
            (original.min.x + original.max.x) / 2.0,
            (original.min.y + original.max.y) / 2.0,
        );
        let middle = self.inside(middle);
        let both = |at: f32, end: f32| at.min(end - at) * 2.0;
        if sx != 0 {
            let x = self
                .inside(Pt::new(side(sx, original.min.x, original.max.x), 0.0))
                .x;
            let dx = p.x - x;
            let room = (self.room_x(x, dx), both(middle.y, self.doc.height as f32));
            let (w, h) = whole(ratio.fit(dx.abs(), 0.0, room));
            let a = Pt::new(x, (middle.y - h / 2.0).floor());
            RectF::from_points(a, a.offset(w.copysign(dx), h))
        } else {
            let y = self
                .inside(Pt::new(0.0, side(sy, original.min.y, original.max.y)))
                .y;
            let dy = p.y - y;
            let room = (both(middle.x, self.doc.width as f32), self.room_y(y, dy));
            let (w, h) = whole(ratio.fit(0.0, dy.abs(), room));
            let a = Pt::new((middle.x - w / 2.0).floor(), y);
            RectF::from_points(a, a.offset(w, h.copysign(dy)))
        }
    }

    fn inside(&self, p: Pt) -> Pt {
        Pt::new(
            p.x.clamp(0.0, self.doc.width as f32),
            p.y.clamp(0.0, self.doc.height as f32),
        )
    }

    fn room_x(&self, from: f32, towards: f32) -> f32 {
        if towards < 0.0 {
            from
        } else {
            self.doc.width as f32 - from
        }
    }

    fn room_y(&self, from: f32, towards: f32) -> f32 {
        if towards < 0.0 {
            from
        } else {
            self.doc.height as f32 - from
        }
    }
}

#[cfg(test)]
#[path = "cropping_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cropping_undo_tests.rs"]
mod undo_tests;

#[cfg(test)]
#[path = "cropping_frame_tests.rs"]
mod frame_tests;
