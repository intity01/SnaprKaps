//! The editor canvas kept between frames. When shapes are only added on top (the usual case:
//! a stroke was just let go), only the new shapes are drawn over the previous pixels and only
//! their area has to reach the screen again. Anything else (undo, move, recolour, edit text)
//! renders everything again. The pixels are always the same as [`export::render`].
//!
//! [`export::render`]: crate::export::render

use tiny_skia::Pixmap;

use crate::export::{draw, to_pixmap};
use crate::image::Image;
use crate::shape::Shape;
use crate::text::Fonts;

/// What changed in the pixels since the last update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirty {
    None,
    All,
    /// Image pixels `x, y` (top left), `w × h`, inside the image.
    Area {
        x: u32,
        y: u32,
        w: u32,
        h: u32,
    },
}

pub struct Canvas {
    pm: Pixmap,
    drawn: Vec<Shape>,
}

/// Pixels a shape can touch beyond its [`Shape::bounds`] (arrow heads, round caps,
/// anti-aliasing). `None`: not drawn incrementally (text bounds are only an estimate).
fn margin(shape: &Shape) -> Option<f32> {
    match shape {
        Shape::Text { .. } => None,
        Shape::Arrow { style, .. }
        | Shape::Rect { style, .. }
        | Shape::Pen { style, .. }
        | Shape::Highlight { style, .. } => Some((style.width * 4.0).max(12.0) + 2.0),
        _ => Some(2.0),
    }
}

impl Canvas {
    /// `shapes` drawn over `base`, bottom first.
    pub fn new(base: &Image, shapes: &[Shape], fonts: Option<&Fonts>) -> Self {
        let mut pm = to_pixmap(base);
        for s in shapes {
            draw(&mut pm, s, fonts);
        }
        Self {
            pm,
            drawn: shapes.to_vec(),
        }
    }

    pub fn width(&self) -> u32 {
        self.pm.width()
    }

    pub fn height(&self) -> u32 {
        self.pm.height()
    }

    /// Brings the pixels up to `shapes`; says which part changed.
    pub fn update(&mut self, base: &Image, shapes: &[Shape], fonts: Option<&Fonts>) -> Dirty {
        if shapes == self.drawn.as_slice() {
            return Dirty::None;
        }
        let n = self.drawn.len();
        let added = shapes.len() > n && shapes[..n] == self.drawn[..];
        let margins: Option<Vec<f32>> = if added {
            shapes[n..].iter().map(margin).collect()
        } else {
            None
        };
        let Some(margins) = margins else {
            *self = Self::new(base, shapes, fonts);
            return Dirty::All;
        };
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for (s, m) in shapes[n..].iter().zip(margins) {
            draw(&mut self.pm, s, fonts);
            let b = s.bounds();
            x0 = x0.min(b.min.x - m);
            y0 = y0.min(b.min.y - m);
            x1 = x1.max(b.max.x + m);
            y1 = y1.max(b.max.y + m);
        }
        self.drawn = shapes.to_vec();
        let (w, h) = (self.pm.width() as f32, self.pm.height() as f32);
        let (x0, y0) = (x0.floor().clamp(0.0, w), y0.floor().clamp(0.0, h));
        let (x1, y1) = (x1.ceil().clamp(0.0, w), y1.ceil().clamp(0.0, h));
        if x1 <= x0 || y1 <= y0 {
            return Dirty::None;
        }
        Dirty::Area {
            x: x0 as u32,
            y: y0 as u32,
            w: (x1 - x0) as u32,
            h: (y1 - y0) as u32,
        }
    }

    /// RGBA bytes (alpha 255) of the given area; the whole canvas for [`Dirty::All`].
    pub fn rgba(&self, x: u32, y: u32, w: u32, h: u32) -> Vec<u8> {
        let stride = self.pm.width() as usize * 4;
        let data = self.pm.data();
        let mut out = Vec::with_capacity(w as usize * h as usize * 4);
        for row in y..y + h {
            let start = row as usize * stride + x as usize * 4;
            out.extend_from_slice(&data[start..start + w as usize * 4]);
        }
        for px in out.chunks_exact_mut(4) {
            px[3] = 0xFF;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Doc;
    use crate::export::render;
    use crate::shape::{Pt, RectF, Rgba, Style};

    fn style(width: f32) -> Style {
        Style {
            color: Rgba(255, 0, 0, 255),
            width,
        }
    }

    fn same_as_render(base: &Image, c: &Canvas, shapes: &[Shape]) {
        let mut doc = Doc::new(base.width, base.height);
        doc.shapes = shapes.to_vec();
        let want = render(base, &doc, None).to_rgba();
        assert_eq!(c.rgba(0, 0, c.width(), c.height()), want);
    }

    #[test]
    fn adding_shapes_draws_only_them_and_matches_a_full_render() {
        let base = Image::filled(200, 120, [10, 20, 30, 255]);
        let mut shapes = Vec::new();
        let mut c = Canvas::new(&base, &shapes, None);
        shapes.push(Shape::Pen {
            points: vec![Pt::new(10.0, 10.0), Pt::new(60.0, 40.0)],
            style: style(4.0),
        });
        let d = c.update(&base, &shapes, None);
        let Dirty::Area { x, y, w, h } = d else {
            panic!("expected an area, got {d:?}");
        };
        assert!(
            x <= 8 && y <= 8 && x + w >= 62 && y + h >= 42 && w < 200,
            "{d:?}"
        );
        shapes.push(Shape::Arrow {
            from: Pt::new(100.0, 100.0),
            to: Pt::new(190.0, 20.0),
            style: style(2.0),
        });
        shapes.push(Shape::Blur {
            rect: RectF::from_points(Pt::new(0.0, 0.0), Pt::new(50.0, 50.0)),
        });
        assert!(matches!(c.update(&base, &shapes, None), Dirty::Area { .. }));
        same_as_render(&base, &c, &shapes);
        assert_eq!(c.update(&base, &shapes, None), Dirty::None);
    }

    #[test]
    fn removing_or_changing_a_shape_renders_everything() {
        let base = Image::filled(80, 60, [200, 200, 200, 255]);
        let pen = Shape::Pen {
            points: vec![Pt::new(5.0, 5.0), Pt::new(70.0, 50.0)],
            style: style(3.0),
        };
        let mut c = Canvas::new(&base, std::slice::from_ref(&pen), None);
        assert_eq!(c.update(&base, &[], None), Dirty::All);
        same_as_render(&base, &c, &[]);
        let text = Shape::Text {
            at: Pt::new(1.0, 1.0),
            text: "a".into(),
            size: 12.0,
            color: Rgba(0, 0, 0, 255),
        };
        assert_eq!(c.update(&base, &[text], None), Dirty::All);
    }
}
