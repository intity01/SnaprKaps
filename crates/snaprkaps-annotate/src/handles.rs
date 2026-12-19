//! Handles on a selected shape or the crop: where they are, which one a press hits, and the
//! shape after a handle is dragged. In image pixels, without a window.

use crate::shape::{Pt, RectF, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    /// A rectangle's corner or edge, clockwise from the top-left corner: 0 top-left, 1 top,
    /// 2 top-right, 3 right, 4 bottom-right, 5 bottom, 6 bottom-left, 7 left.
    Rect(u8),
    /// An arrow's tail.
    From,
    /// An arrow's head.
    To,
}

impl Handle {
    /// For a rectangle handle: whether it moves the left/right and top/bottom side
    /// (-1 the min side, 1 the max side, 0 neither).
    pub fn sides(self) -> (i8, i8) {
        match self {
            Handle::Rect(i) => [
                (-1, -1),
                (0, -1),
                (1, -1),
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
            ][i as usize % 8],
            _ => (0, 0),
        }
    }
}

/// The eight handles of a rectangle.
pub fn of_rect(r: RectF) -> Vec<(Handle, Pt)> {
    let mx = (r.min.x + r.max.x) / 2.0;
    let my = (r.min.y + r.max.y) / 2.0;
    (0..8u8)
        .map(|i| {
            let h = Handle::Rect(i);
            let (sx, sy) = h.sides();
            let x = [r.min.x, mx, r.max.x][(sx + 1) as usize];
            let y = [r.min.y, my, r.max.y][(sy + 1) as usize];
            (h, Pt::new(x, y))
        })
        .collect()
}

/// The handles of a shape; shapes that can only be moved have none.
pub fn of_shape(s: &Shape) -> Vec<(Handle, Pt)> {
    match s {
        Shape::Arrow { from, to, .. } => vec![(Handle::From, *from), (Handle::To, *to)],
        Shape::Rect { rect, .. } | Shape::Blur { rect } | Shape::Pixelate { rect } => {
            of_rect(*rect)
        }
        _ => Vec::new(),
    }
}

/// The handle within `tol` of `p`, the nearest if several are.
pub fn hit(handles: &[(Handle, Pt)], p: Pt, tol: f32) -> Option<Handle> {
    handles
        .iter()
        .map(|(h, at)| (*h, at.dist(p)))
        .filter(|(_, d)| *d <= tol)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(h, _)| h)
}

/// `r` with the sides `h` holds moved to `p`; dragging past the opposite side flips it.
pub fn drag_rect(r: RectF, h: Handle, p: Pt) -> RectF {
    let (sx, sy) = h.sides();
    let (mut a, mut b) = (r.min, r.max);
    match sx {
        -1 => a.x = p.x,
        1 => b.x = p.x,
        _ => {}
    }
    match sy {
        -1 => a.y = p.y,
        1 => b.y = p.y,
        _ => {}
    }
    RectF::from_points(a, b)
}

/// `original` with handle `h` dragged to `p`.
pub fn drag_shape(original: &Shape, h: Handle, p: Pt) -> Shape {
    let mut s = original.clone();
    match (&mut s, h) {
        (Shape::Arrow { from, .. }, Handle::From) => *from = p,
        (Shape::Arrow { to, .. }, Handle::To) => *to = p,
        (
            Shape::Rect { rect, .. } | Shape::Blur { rect } | Shape::Pixelate { rect },
            Handle::Rect(_),
        ) => *rect = drag_rect(*rect, h, p),
        _ => {}
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::{Rgba, Style};

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> RectF {
        RectF::from_points(Pt::new(x0, y0), Pt::new(x1, y1))
    }

    #[test]
    fn a_rectangle_has_corners_and_edge_middles() {
        let hs = of_rect(rect(0.0, 0.0, 100.0, 50.0));
        assert_eq!(hs.len(), 8);
        assert_eq!(hs[0], (Handle::Rect(0), Pt::new(0.0, 0.0)));
        assert_eq!(hs[3], (Handle::Rect(3), Pt::new(100.0, 25.0)));
        assert_eq!(hs[4], (Handle::Rect(4), Pt::new(100.0, 50.0)));
    }

    #[test]
    fn corners_resize_both_ways_and_edges_one() {
        let r = rect(10.0, 10.0, 50.0, 50.0);
        assert_eq!(
            drag_rect(r, Handle::Rect(4), Pt::new(80.0, 70.0)),
            rect(10.0, 10.0, 80.0, 70.0)
        );
        assert_eq!(
            drag_rect(r, Handle::Rect(1), Pt::new(999.0, 0.0)),
            rect(10.0, 0.0, 50.0, 50.0)
        );
        // Past the opposite side, the rectangle flips instead of going negative.
        assert_eq!(
            drag_rect(r, Handle::Rect(7), Pt::new(70.0, 0.0)),
            rect(50.0, 10.0, 70.0, 50.0)
        );
    }

    #[test]
    fn arrow_ends_move_separately() {
        let style = Style {
            color: Rgba::RED,
            width: 4.0,
        };
        let a = Shape::Arrow {
            from: Pt::new(0.0, 0.0),
            to: Pt::new(10.0, 0.0),
            style,
        };
        assert_eq!(of_shape(&a).len(), 2);
        let moved = drag_shape(&a, Handle::To, Pt::new(30.0, 40.0));
        assert_eq!(
            moved,
            Shape::Arrow {
                from: Pt::new(0.0, 0.0),
                to: Pt::new(30.0, 40.0),
                style
            }
        );
    }

    #[test]
    fn the_nearest_handle_within_reach_wins() {
        let hs = of_rect(rect(0.0, 0.0, 10.0, 10.0));
        assert_eq!(hit(&hs, Pt::new(9.0, 9.5), 3.0), Some(Handle::Rect(4)));
        assert_eq!(hit(&hs, Pt::new(30.0, 30.0), 3.0), None);
    }
}
