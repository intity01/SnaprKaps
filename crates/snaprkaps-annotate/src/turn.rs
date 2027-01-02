//! Quarter turns: the picture, the shapes on it and the crop, without touching a pixel's
//! colour. Words and step numbers move with the picture but stay upright, so they can be read.

use crate::doc::Doc;
use crate::image::Image;
use crate::shape::{Pt, RectF, Shape};

/// Where `p` of a picture `height` high lands after a quarter turn clockwise.
fn turn_pt(p: Pt, height: f32) -> Pt {
    Pt::new(height - p.y, p.x)
}

fn turn_rect(r: RectF, height: f32) -> RectF {
    RectF::from_points(turn_pt(r.min, height), turn_pt(r.max, height))
}

fn turn_shape(s: &mut Shape, height: f32) {
    match s {
        Shape::Arrow { from, to, .. } => {
            *from = turn_pt(*from, height);
            *to = turn_pt(*to, height);
        }
        Shape::Rect { rect, .. } | Shape::Blur { rect } | Shape::Pixelate { rect } => {
            *rect = turn_rect(*rect, height);
        }
        Shape::Pen { points, .. } | Shape::Highlight { points, .. } => {
            points.iter_mut().for_each(|p| *p = turn_pt(*p, height));
        }
        Shape::Step { center, .. } => *center = turn_pt(*center, height),
        Shape::Text { .. } => {
            let b = s.bounds();
            let (cx, cy) = ((b.min.x + b.max.x) / 2.0, (b.min.y + b.max.y) / 2.0);
            let to = turn_pt(Pt::new(cx, cy), height);
            s.translate(to.x - cx, to.y - cy);
        }
    }
}

impl Doc {
    /// Turns the document `quarters` quarter turns clockwise. The base picture must be turned
    /// to match: see [`Image::turned`] and [`Doc::turns`].
    pub fn turn(&mut self, quarters: u8) {
        for _ in 0..quarters % 4 {
            let height = self.height as f32;
            self.shapes.iter_mut().for_each(|s| turn_shape(s, height));
            self.crop = self.crop.map(|c| turn_rect(c, height));
            (self.width, self.height) = (self.height, self.width);
            self.turns = (self.turns + 1) % 4;
        }
    }
}

impl Image {
    /// This picture after `quarters` quarter turns clockwise, pixel for pixel.
    pub fn turned(&self, quarters: u8) -> Image {
        let (w, h) = (self.width as usize, self.height as usize);
        let pixel = |x: usize, y: usize| &self.data[(y * w + x) * 4..][..4];
        let mut data = Vec::with_capacity(self.data.len());
        let (width, height) = match quarters % 4 {
            0 => return self.clone(),
            1 => {
                for y in 0..w {
                    for x in 0..h {
                        data.extend_from_slice(pixel(y, h - 1 - x));
                    }
                }
                (self.height, self.width)
            }
            2 => {
                for px in self.data.chunks_exact(4).rev() {
                    data.extend_from_slice(px);
                }
                (self.width, self.height)
            }
            _ => {
                for y in 0..w {
                    for x in 0..h {
                        data.extend_from_slice(pixel(w - 1 - y, x));
                    }
                }
                (self.height, self.width)
            }
        };
        Image {
            width,
            height,
            data,
        }
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
mod tests;
