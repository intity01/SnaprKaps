//! Annotation shapes, in image pixel coordinates.

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

impl Pt {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn dist(self, o: Pt) -> f32 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }

    pub fn offset(self, dx: f32, dy: f32) -> Pt {
        Pt::new(self.x + dx, self.y + dy)
    }
}

/// An axis-aligned rectangle with `min` at the top left.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RectF {
    pub min: Pt,
    pub max: Pt,
}

impl RectF {
    /// The rectangle spanned by two corners, in any order.
    pub fn from_points(a: Pt, b: Pt) -> Self {
        Self {
            min: Pt::new(a.x.min(b.x), a.y.min(b.y)),
            max: Pt::new(a.x.max(b.x), a.y.max(b.y)),
        }
    }

    pub fn width(&self) -> f32 {
        self.max.x - self.min.x
    }

    pub fn height(&self) -> f32 {
        self.max.y - self.min.y
    }

    /// Less than one pixel wide or high.
    pub fn is_empty(&self) -> bool {
        self.width() < 1.0 || self.height() < 1.0
    }

    pub fn contains(&self, p: Pt) -> bool {
        p.x >= self.min.x && p.x <= self.max.x && p.y >= self.min.y && p.y <= self.max.y
    }

    pub fn expand(&self, m: f32) -> RectF {
        RectF {
            min: self.min.offset(-m, -m),
            max: self.max.offset(m, m),
        }
    }

    pub fn offset(&self, dx: f32, dy: f32) -> RectF {
        RectF {
            min: self.min.offset(dx, dy),
            max: self.max.offset(dx, dy),
        }
    }

    /// Whole pixels `(x, y, w, h)` covered inside a `w`×`h` image; `None` if nothing is.
    pub fn to_pixels(&self, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
        let x0 = self.min.x.round().clamp(0.0, w as f32) as u32;
        let y0 = self.min.y.round().clamp(0.0, h as f32) as u32;
        let x1 = self.max.x.round().clamp(0.0, w as f32) as u32;
        let y1 = self.max.y.round().clamp(0.0, h as f32) as u32;
        (x1 > x0 && y1 > y0).then_some((x0, y0, x1 - x0, y1 - y0))
    }
}

/// Straight (not premultiplied) 8-bit RGBA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);

impl Rgba {
    pub const WHITE: Rgba = Rgba(255, 255, 255, 255);
    pub const RED: Rgba = Rgba(255, 59, 48, 255);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub color: Rgba,
    pub width: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Arrow {
        from: Pt,
        to: Pt,
        style: Style,
    },
    Rect {
        rect: RectF,
        style: Style,
    },
    Pen {
        points: Vec<Pt>,
        style: Style,
    },
    /// Like `Pen`, but drawn translucent and wide.
    Highlight {
        points: Vec<Pt>,
        style: Style,
    },
    /// `at` is the top-left corner of the first line; `size` is the font size in pixels.
    Text {
        at: Pt,
        text: String,
        size: f32,
        color: Rgba,
    },
    /// A numbered badge for "step 1, step 2, ..." screenshots.
    Step {
        center: Pt,
        number: u32,
        radius: f32,
        color: Rgba,
    },
    Blur {
        rect: RectF,
    },
    Pixelate {
        rect: RectF,
    },
}

fn segment_dist(p: Pt, a: Pt, b: Pt) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    if len2 == 0.0 {
        return p.dist(a);
    }
    let t = (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0);
    p.dist(Pt::new(a.x + t * dx, a.y + t * dy))
}

fn polyline_dist(p: Pt, pts: &[Pt]) -> f32 {
    match pts {
        [] => f32::INFINITY,
        [one] => p.dist(*one),
        _ => pts
            .windows(2)
            .map(|w| segment_dist(p, w[0], w[1]))
            .fold(f32::INFINITY, f32::min),
    }
}

fn points_bounds(pts: &[Pt]) -> RectF {
    let first = pts.first().copied().unwrap_or_default();
    pts.iter().fold(RectF::from_points(first, first), |r, p| {
        RectF::from_points(
            Pt::new(r.min.x.min(p.x), r.min.y.min(p.y)),
            Pt::new(r.max.x.max(p.x), r.max.y.max(p.y)),
        )
    })
}

impl Shape {
    /// Rough bounds, for selection outlines and hit tests. Text uses an estimate; the
    /// editor measures text exactly where it matters.
    pub fn bounds(&self) -> RectF {
        match self {
            Shape::Arrow { from, to, style } => {
                RectF::from_points(*from, *to).expand(style.width * 2.0)
            }
            Shape::Rect { rect, style } => rect.expand(style.width / 2.0),
            Shape::Pen { points, style } | Shape::Highlight { points, style } => {
                points_bounds(points).expand(style.width / 2.0)
            }
            Shape::Text { at, text, size, .. } => {
                let lines = text.lines().count().max(1) as f32;
                let cols = text.lines().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
                RectF::from_points(*at, at.offset(cols * size * 0.6, lines * size * 1.3))
            }
            Shape::Step { center, radius, .. } => {
                RectF::from_points(*center, *center).expand(*radius)
            }
            Shape::Blur { rect } | Shape::Pixelate { rect } => *rect,
        }
    }

    /// Whether `p` is on the shape, within `tol` pixels. Rectangles count only on their
    /// outline so shapes drawn inside them stay reachable.
    pub fn hit(&self, p: Pt, tol: f32) -> bool {
        match self {
            Shape::Arrow { from, to, style } => {
                segment_dist(p, *from, *to) <= style.width / 2.0 + tol
            }
            Shape::Rect { rect, style } => {
                let (a, b) = (rect.min, rect.max);
                let corners = [a, Pt::new(b.x, a.y), b, Pt::new(a.x, b.y), a];
                polyline_dist(p, &corners) <= style.width / 2.0 + tol
            }
            Shape::Pen { points, style } | Shape::Highlight { points, style } => {
                polyline_dist(p, points) <= style.width / 2.0 + tol
            }
            _ => self.bounds().expand(tol).contains(p),
        }
    }

    pub fn translate(&mut self, dx: f32, dy: f32) {
        match self {
            Shape::Arrow { from, to, .. } => {
                *from = from.offset(dx, dy);
                *to = to.offset(dx, dy);
            }
            Shape::Rect { rect, .. } | Shape::Blur { rect } | Shape::Pixelate { rect } => {
                *rect = rect.offset(dx, dy)
            }
            Shape::Pen { points, .. } | Shape::Highlight { points, .. } => {
                points.iter_mut().for_each(|p| *p = p.offset(dx, dy))
            }
            Shape::Text { at, .. } => *at = at.offset(dx, dy),
            Shape::Step { center, .. } => *center = center.offset(dx, dy),
        }
    }

    /// The shape's colour, if it has one (effects do not).
    pub fn color(&self) -> Option<Rgba> {
        match self {
            Shape::Arrow { style, .. }
            | Shape::Rect { style, .. }
            | Shape::Pen { style, .. }
            | Shape::Highlight { style, .. } => Some(style.color),
            Shape::Text { color, .. } | Shape::Step { color, .. } => Some(*color),
            Shape::Blur { .. } | Shape::Pixelate { .. } => None,
        }
    }

    /// Recolours the shape. A highlighter keeps its own transparency.
    pub fn set_color(&mut self, c: Rgba) {
        match self {
            Shape::Highlight { style, .. } => style.color = Rgba(c.0, c.1, c.2, style.color.3),
            Shape::Arrow { style, .. } | Shape::Rect { style, .. } | Shape::Pen { style, .. } => {
                style.color = c
            }
            Shape::Text { color, .. } | Shape::Step { color, .. } => *color = c,
            Shape::Blur { .. } | Shape::Pixelate { .. } => {}
        }
    }

    /// Sets the stroke width; for text and steps it scales the size instead.
    pub fn set_width(&mut self, w: f32) {
        match self {
            Shape::Arrow { style, .. }
            | Shape::Rect { style, .. }
            | Shape::Pen { style, .. }
            | Shape::Highlight { style, .. } => style.width = w,
            Shape::Text { size, .. } => *size = (w * 6.0).clamp(10.0, 200.0),
            Shape::Step { radius, .. } => *radius = (w * 4.0).clamp(8.0, 80.0),
            Shape::Blur { .. } | Shape::Pixelate { .. } => {}
        }
    }
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;
