//! The shape of a drag: the outline it will be cut to and the ratio its sides are held to.

use super::{PickKind, Selection};
use crate::cut::{Cut, Ratio};
use crate::geometry::{Point, Rect};

impl Selection {
    /// The outline a dragged region is cut to.
    pub fn cut(&self) -> Cut {
        self.cut
    }

    /// The ratio a drag is held to, whether chosen or because the outline needs it.
    pub fn ratio(&self) -> Ratio {
        self.cut.ratio(self.ratio)
    }

    pub fn set_cut(&mut self, cut: Cut) {
        self.cut = cut;
    }

    /// Holds drags to `ratio`; a circle that is no longer square becomes an ellipse.
    pub fn set_ratio(&mut self, ratio: Ratio) {
        self.ratio = ratio;
        if self.cut == Cut::Circle && ratio != Ratio::Square {
            self.cut = Cut::Ellipse;
        }
    }

    /// Holds the drag square for as long as `on`, whatever ratio was chosen.
    pub fn hold_square(&mut self, on: bool) {
        self.square = on;
    }

    /// The outline of what was picked: only a dragged region is cut.
    pub fn picked_cut(&self) -> Cut {
        match self.last_pick {
            Some(PickKind::Dragged) => self.cut,
            _ => Cut::Rect,
        }
    }

    /// The rectangle of a drag from `a` to `b`, on screen and in the held ratio.
    pub(super) fn clip(&self, a: Point, b: Point) -> Rect {
        let bounds = self.desktop.bounds();
        let ratio = if self.square {
            Ratio::Square
        } else {
            self.ratio()
        };
        if ratio == Ratio::Free {
            let r = Rect::from_corners(a, b);
            return r.intersect(&bounds).unwrap_or(r);
        }
        // From the pixel at `a` towards `b`; both ends count, as in `from_corners`.
        let (left, up) = (b.x < a.x, b.y < a.y);
        let room_x = if left {
            a.x - bounds.left + 1
        } else {
            bounds.right - a.x
        };
        let room_y = if up {
            a.y - bounds.top + 1
        } else {
            bounds.bottom - a.y
        };
        let (dx, dy) = ((b.x - a.x).abs() + 1, (b.y - a.y).abs() + 1);
        let (w, h) = ratio.fit(dx as f32, dy as f32, (room_x as f32, room_y as f32));
        let (w, h) = ((w.round() as i32).max(1), (h.round() as i32).max(1));
        let x = if left { a.x + 1 - w } else { a.x };
        let y = if up { a.y + 1 - h } else { a.y };
        Rect::from_size(x, y, w, h)
    }
}
