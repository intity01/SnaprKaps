//! The editor canvas kept between frames. When shapes are only added on top (the usual case:
//! a stroke was just let go), only the new shapes are drawn over the previous pixels and only
//! their area has to reach the screen again. Other changes (undo, move, resize, recolour,
//! delete) render again only the area the changed shapes cover ([`repaint`]); a change to a
//! text shape renders everything. The pixels are always the same as [`export::render`].
//!
//! [`export::render`]: crate::export::render

use tiny_skia::Pixmap;

use crate::export::{draw, to_pixmap};
use crate::image::Image;
use crate::repaint::{self, margin};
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
    /// Where [`repaint`] draws; made on the first area render.
    scratch: Option<Pixmap>,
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
            scratch: None,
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
        if !added {
            return self.repaint(base, shapes, fonts);
        }
        let margins: Option<Vec<f32>> = shapes[n..].iter().map(margin).collect();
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

    /// Renders again the area covered by the shapes that differ between the drawn list and
    /// `shapes` (the run between their common start and common end, old and new).
    fn repaint(&mut self, base: &Image, shapes: &[Shape], fonts: Option<&Fonts>) -> Dirty {
        let old = &self.drawn;
        let start = old.iter().zip(shapes).take_while(|(a, b)| a == b).count();
        let room = old.len().min(shapes.len()) - start;
        let end = old
            .iter()
            .rev()
            .zip(shapes.iter().rev())
            .take(room)
            .take_while(|(a, b)| a == b)
            .count();
        let changed: Vec<&Shape> = old[start..old.len() - end]
            .iter()
            .chain(&shapes[start..shapes.len() - end])
            .collect();
        let (w, h) = (self.pm.width(), self.pm.height());
        let area = repaint::area(&changed, shapes, w, h);
        // A large area costs about what a full render does.
        let Some(area) = area.filter(|a| a.is_none_or(|a| (a.2 - a.0) * (a.3 - a.1) < w * h / 2))
        else {
            *self = Self::new(base, shapes, fonts);
            return Dirty::All;
        };
        self.drawn = shapes.to_vec();
        let Some(a) = area else {
            return Dirty::None;
        };
        let scratch = self.scratch.get_or_insert_with(|| self.pm.clone());
        repaint::repaint(&mut self.pm, scratch, base, shapes, fonts, a);
        Dirty::Area {
            x: a.0,
            y: a.1,
            w: a.2 - a.0,
            h: a.3 - a.1,
        }
    }

    /// Red, green and blue of one pixel inside the canvas.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let i = (y as usize * self.pm.width() as usize + x as usize) * 4;
        let data = self.pm.data();
        [data[i], data[i + 1], data[i + 2]]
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
#[path = "canvas_tests.rs"]
mod tests;
