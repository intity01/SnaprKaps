//! Integer points and rectangles in physical pixels.

/// A point in physical pixels. Coordinates can be negative (monitors left of or above the
/// primary one).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// A half-open rectangle: `left..right` by `top..bottom`. An empty rectangle has
/// `right <= left` or `bottom <= top`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub const fn from_size(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self::new(x, y, x + width, y + height)
    }

    /// The rectangle spanned by two corner points, in any order. The pixel under `b` is
    /// included, so a drag from (0,0) to (0,0) selects one pixel.
    pub fn from_corners(a: Point, b: Point) -> Self {
        Self::new(
            a.x.min(b.x),
            a.y.min(b.y),
            a.x.max(b.x) + 1,
            a.y.max(b.y) + 1,
        )
    }

    pub const fn width(&self) -> i32 {
        if self.right > self.left {
            self.right - self.left
        } else {
            0
        }
    }

    pub const fn height(&self) -> i32 {
        if self.bottom > self.top {
            self.bottom - self.top
        } else {
            0
        }
    }

    pub const fn is_empty(&self) -> bool {
        self.width() == 0 || self.height() == 0
    }

    pub const fn contains(&self, p: Point) -> bool {
        p.x >= self.left && p.x < self.right && p.y >= self.top && p.y < self.bottom
    }

    /// The overlap of two rectangles, or `None` when they do not overlap.
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let r = Rect::new(
            self.left.max(other.left),
            self.top.max(other.top),
            self.right.min(other.right),
            self.bottom.min(other.bottom),
        );
        (!r.is_empty()).then_some(r)
    }

    /// The smallest rectangle holding both. An empty side is ignored.
    pub fn union(&self, other: &Rect) -> Rect {
        if self.is_empty() {
            return *other;
        }
        if other.is_empty() {
            return *self;
        }
        Rect::new(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }

    /// The same rectangle moved by `-origin`, so `origin` becomes (0,0).
    pub const fn relative_to(&self, origin: Point) -> Rect {
        Rect::new(
            self.left - origin.x,
            self.top - origin.y,
            self.right - origin.x,
            self.bottom - origin.y,
        )
    }

    /// Four bands, `thickness` pixels wide, along the inside of the edges: a frame that stays
    /// on screen when the rectangle touches the screen's edges. They never leave the
    /// rectangle; on one narrower than two bands they overlap.
    pub fn inner_frame(&self, thickness: i32) -> [Rect; 4] {
        let across = thickness.clamp(0, self.width());
        let down = thickness.clamp(0, self.height());
        [
            Rect::new(self.left, self.top, self.right, self.top + down),
            Rect::new(self.left, self.bottom - down, self.right, self.bottom),
            Rect::new(self.left, self.top, self.left + across, self.bottom),
            Rect::new(self.right - across, self.top, self.right, self.bottom),
        ]
    }

    pub const fn top_left(&self) -> Point {
        Point::new(self.left, self.top)
    }

    /// The point inside the rectangle nearest to `p`.
    pub fn clamp(&self, p: Point) -> Point {
        Point::new(
            p.x.clamp(self.left, (self.right - 1).max(self.left)),
            p.y.clamp(self.top, (self.bottom - 1).max(self.top)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_in_any_order_give_the_same_rect() {
        let a = Point::new(10, 40);
        let b = Point::new(-5, 2);
        assert_eq!(Rect::from_corners(a, b), Rect::new(-5, 2, 11, 41));
        assert_eq!(Rect::from_corners(b, a), Rect::new(-5, 2, 11, 41));
    }

    #[test]
    fn a_click_selects_one_pixel() {
        let r = Rect::from_corners(Point::new(3, 3), Point::new(3, 3));
        assert_eq!((r.width(), r.height()), (1, 1));
    }

    #[test]
    fn intersect_and_union() {
        let a = Rect::new(0, 0, 10, 10);
        let b = Rect::new(5, -5, 20, 5);
        assert_eq!(a.intersect(&b), Some(Rect::new(5, 0, 10, 5)));
        assert_eq!(a.union(&b), Rect::new(0, -5, 20, 10));
        assert_eq!(
            a.intersect(&Rect::new(10, 0, 20, 10)),
            None,
            "touching edges do not overlap"
        );
        assert_eq!(Rect::default().union(&a), a);
    }

    #[test]
    fn the_frame_lies_inside_even_on_a_full_screen() {
        let screen = Rect::new(0, 0, 1920, 1080);
        assert_eq!(
            screen.inner_frame(3),
            [
                Rect::new(0, 0, 1920, 3),
                Rect::new(0, 1077, 1920, 1080),
                Rect::new(0, 0, 3, 1080),
                Rect::new(1917, 0, 1920, 1080),
            ]
        );
    }

    #[test]
    fn the_frame_of_a_tiny_rect_stays_inside_it() {
        let tiny = Rect::new(10, 20, 14, 21);
        for band in tiny.inner_frame(3) {
            assert_eq!(band.intersect(&tiny), Some(band));
        }
    }

    #[test]
    fn clamp_keeps_points_inside() {
        let r = Rect::new(-100, 0, 100, 50);
        assert_eq!(r.clamp(Point::new(500, -9)), Point::new(99, 0));
        assert_eq!(r.clamp(Point::new(-500, 70)), Point::new(-100, 49));
    }
}
