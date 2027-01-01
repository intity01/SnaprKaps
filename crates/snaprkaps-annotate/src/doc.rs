//! The editable document (shapes over a captured image) and its undo history.

use snaprkaps_core::Ratio;

use crate::mask::Mask;
use crate::shape::{Pt, RectF, Shape};

/// Shapes over an image of `width`×`height` pixels, plus an optional crop.
#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    pub width: u32,
    pub height: u32,
    /// Bottom first: later shapes are drawn over earlier ones.
    pub shapes: Vec<Shape>,
    pub crop: Option<RectF>,
    /// The crop's outline and what happens outside it.
    pub mask: Mask,
    /// Quarter turns clockwise since the capture (0 to 3); the picture the shapes are drawn on
    /// must be turned as often.
    pub turns: u8,
    /// The ratio the crop was held to when this state was stored for undo.
    pub(crate) held: Ratio,
}

impl Doc {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            shapes: Vec::new(),
            crop: None,
            mask: Mask::default(),
            turns: 0,
            held: Ratio::Free,
        }
    }

    /// The number the next step badge gets: one more than the largest so far.
    pub fn next_step(&self) -> u32 {
        self.shapes
            .iter()
            .filter_map(|s| match s {
                Shape::Step { number, .. } => Some(*number),
                _ => None,
            })
            .max()
            .unwrap_or(0)
            + 1
    }

    /// Index of the topmost shape under `p`.
    pub fn hit(&self, p: Pt, tol: f32) -> Option<usize> {
        self.shapes.iter().rposition(|s| s.hit(p, tol))
    }

    /// The exported area `(x, y, w, h)`: the crop, or the whole image when nothing is cut away.
    pub fn output_rect(&self) -> (u32, u32, u32, u32) {
        if self.mask.spotlight {
            return (0, 0, self.width, self.height);
        }
        self.focus_rect()
    }

    /// The area the outline is drawn on: the crop clamped to the image, or the whole image.
    pub fn focus_rect(&self) -> (u32, u32, u32, u32) {
        self.crop
            .and_then(|c| c.to_pixels(self.width, self.height))
            .unwrap_or((0, 0, self.width, self.height))
    }
}

/// Snapshot undo: call [`History::record`] just before changing the document.
#[derive(Debug)]
pub struct History {
    past: Vec<Doc>,
    future: Vec<Doc>,
    limit: usize,
}

impl History {
    /// Keeps at most `limit` steps (the oldest are dropped).
    pub fn new(limit: usize) -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Remembers `doc` as it is now, before an edit. Clears redo.
    pub fn record(&mut self, doc: &Doc) {
        if self.past.len() == self.limit {
            self.past.remove(0);
        }
        self.past.push(doc.clone());
        self.future.clear();
    }

    pub fn undo(&mut self, doc: &mut Doc) -> bool {
        let Some(prev) = self.past.pop() else {
            return false;
        };
        self.future.push(doc.clone());
        *doc = prev;
        true
    }

    pub fn redo(&mut self, doc: &mut Doc) -> bool {
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past.push(doc.clone());
        *doc = next;
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{Rgba, Style};

    fn pen(x: f32) -> Shape {
        Shape::Pen {
            points: vec![Pt::new(x, 0.0)],
            style: Style {
                color: Rgba::RED,
                width: 2.0,
            },
        }
    }

    #[test]
    fn undo_and_redo_walk_back_and_forth() {
        let mut doc = Doc::new(10, 10);
        let mut h = History::new(500);
        for i in 0..250 {
            h.record(&doc);
            doc.shapes.push(pen(i as f32));
        }
        for _ in 0..200 {
            assert!(h.undo(&mut doc));
        }
        assert_eq!(doc.shapes.len(), 50);
        for _ in 0..200 {
            assert!(h.redo(&mut doc));
        }
        assert_eq!(doc.shapes.len(), 250);
        assert!(!h.redo(&mut doc));
    }

    #[test]
    fn a_new_edit_clears_redo() {
        let mut doc = Doc::new(10, 10);
        let mut h = History::new(10);
        h.record(&doc);
        doc.shapes.push(pen(1.0));
        h.undo(&mut doc);
        assert!(h.can_redo());
        h.record(&doc);
        doc.crop = Some(RectF::from_points(Pt::new(1.0, 1.0), Pt::new(5.0, 5.0)));
        assert!(!h.can_redo());
        assert!(h.undo(&mut doc));
        assert_eq!(doc.crop, None);
    }

    #[test]
    fn history_drops_the_oldest_step_at_its_limit() {
        let mut doc = Doc::new(10, 10);
        let mut h = History::new(3);
        for i in 0..5 {
            h.record(&doc);
            doc.shapes.push(pen(i as f32));
        }
        let mut undone = 0;
        while h.undo(&mut doc) {
            undone += 1;
        }
        assert_eq!(undone, 3);
        assert_eq!(doc.shapes.len(), 2);
    }

    #[test]
    fn steps_count_up_from_the_largest() {
        let mut doc = Doc::new(10, 10);
        assert_eq!(doc.next_step(), 1);
        let step = |n| Shape::Step {
            center: Pt::default(),
            number: n,
            radius: 10.0,
            color: Rgba::RED,
        };
        doc.shapes.extend([step(1), step(4), step(2)]);
        assert_eq!(doc.next_step(), 5);
    }

    #[test]
    fn hit_finds_the_topmost_and_crop_is_clamped() {
        let mut doc = Doc::new(100, 50);
        doc.shapes.extend([pen(5.0), pen(5.0)]);
        assert_eq!(doc.hit(Pt::new(5.0, 0.0), 1.0), Some(1));
        assert_eq!(doc.output_rect(), (0, 0, 100, 50));
        doc.crop = Some(RectF::from_points(
            Pt::new(90.0, 10.0),
            Pt::new(150.0, 20.0),
        ));
        assert_eq!(doc.output_rect(), (90, 10, 10, 10));
    }
}
