//! Flattens a [`Doc`] over its captured image into one picture. The editor shows this same
//! output, so what is exported is what was on screen.

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform,
};

use crate::doc::Doc;
use crate::effects;
use crate::image::Image;
use crate::mask;
use crate::shape::{Pt, Rgba, Shape, Style};
use crate::text::Fonts;

/// Draws every shape over `base` (bottom first) and applies the crop with its outline: outside
/// it the picture is transparent, or darkened under a spotlight. Text and step numbers
/// need `fonts`; without them they are skipped (badges keep their disc).
pub fn export(base: &Image, doc: &Doc, fonts: Option<&Fonts>) -> Image {
    let full = render(base, doc, fonts);
    let (x, y, w, h) = doc.output_rect();
    let mut out = crop(&full, x, y, w, h);
    if doc.mask.spotlight {
        mask::spotlight(&mut out, doc.focus_rect(), doc.mask.cut);
    } else {
        mask::cut_away(&mut out, doc.mask.cut);
    }
    out
}

/// Like [`export`] but without the crop, for the editor canvas.
pub fn render(base: &Image, doc: &Doc, fonts: Option<&Fonts>) -> Image {
    let mut pm = to_pixmap(base);
    for shape in &doc.shapes {
        draw(&mut pm, shape, fonts);
    }
    from_pixmap(&pm)
}

pub(crate) fn to_pixmap(img: &Image) -> Pixmap {
    let mut pm = Pixmap::new(img.width, img.height).expect("Image sizes are never zero");
    pm.data_mut().copy_from_slice(&img.to_rgba());
    pm
}

fn from_pixmap(pm: &Pixmap) -> Image {
    Image::from_rgba(pm.width(), pm.height(), pm.data().to_vec())
        .expect("a pixmap is width*height*4 bytes")
}

fn crop(img: &Image, x: u32, y: u32, w: u32, h: u32) -> Image {
    if (x, y, w, h) == (0, 0, img.width, img.height) {
        return img.clone();
    }
    let stride = img.width as usize * 4;
    let mut data = Vec::with_capacity(w as usize * h as usize * 4);
    for row in y..y + h {
        let start = row as usize * stride + x as usize * 4;
        data.extend_from_slice(&img.data[start..start + w as usize * 4]);
    }
    Image::from_bgra(w, h, data).expect("the crop is inside the image")
}

fn paint(c: Rgba) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c.0, c.1, c.2, c.3));
    p.anti_alias = true;
    p
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width: width.max(0.5),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    }
}

fn polyline(pm: &mut Pixmap, pts: &[Pt], style: Style) {
    let mut pb = PathBuilder::new();
    let Some((first, rest)) = pts.split_first() else {
        return;
    };
    pb.move_to(first.x, first.y);
    if rest.is_empty() {
        // A single click still leaves a dot.
        pb.line_to(first.x + 0.01, first.y);
    }
    rest.iter().for_each(|p| pb.line_to(p.x, p.y));
    if let Some(path) = pb.finish() {
        let s = stroke(style.width);
        pm.stroke_path(&path, &paint(style.color), &s, Transform::identity(), None);
    }
}

fn fill(pm: &mut Pixmap, path: Option<tiny_skia::Path>, c: Rgba) {
    if let Some(path) = path {
        pm.fill_path(
            &path,
            &paint(c),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

fn arrow(pm: &mut Pixmap, from: Pt, to: Pt, style: Style) {
    let len = from.dist(to);
    if len < 1.0 {
        return;
    }
    let (ux, uy) = ((to.x - from.x) / len, (to.y - from.y) / len);
    let head = (style.width * 3.5).max(10.0).min(len);
    let base = Pt::new(to.x - ux * head, to.y - uy * head);
    polyline(pm, &[from, base], style);
    let half = head * 0.55;
    let mut pb = PathBuilder::new();
    pb.move_to(to.x, to.y);
    pb.line_to(base.x - uy * half, base.y + ux * half);
    pb.line_to(base.x + uy * half, base.y - ux * half);
    pb.close();
    fill(pm, pb.finish(), style.color);
}

/// Source-over of a straight-alpha colour at `cov` onto a premultiplied RGBA pixel.
fn blend(pm: &mut Pixmap, x: i32, y: i32, c: Rgba, cov: f32) {
    if x < 0 || y < 0 || x >= pm.width() as i32 || y >= pm.height() as i32 {
        return;
    }
    let a = c.3 as f32 / 255.0 * cov.clamp(0.0, 1.0);
    let i = (y as usize * pm.width() as usize + x as usize) * 4;
    let px = &mut pm.data_mut()[i..i + 4];
    for (k, ch) in [c.0, c.1, c.2, 255].into_iter().enumerate() {
        let src = ch as f32 * a;
        px[k] = (src + px[k] as f32 * (1.0 - a)).round() as u8;
    }
}

fn text(pm: &mut Pixmap, fonts: &Fonts, s: &str, at: Pt, size: f32, c: Rgba) {
    fonts.rasterize(s, at, size, |x, y, cov| blend(pm, x, y, c, cov));
}

fn step(pm: &mut Pixmap, center: Pt, n: u32, radius: f32, c: Rgba, fonts: Option<&Fonts>) {
    fill(pm, PathBuilder::from_circle(center.x, center.y, radius), c);
    let Some(fonts) = fonts else { return };
    let label = n.to_string();
    let size = radius * if label.len() > 2 { 0.9 } else { 1.2 };
    let (w, h) = fonts.measure(&label, size);
    let at = Pt::new(center.x - w / 2.0, center.y - h / 2.0);
    // White on light colours is unreadable; pick by luminance.
    let lum = 0.299 * c.0 as f32 + 0.587 * c.1 as f32 + 0.114 * c.2 as f32;
    let ink = if lum > 170.0 {
        Rgba(0, 0, 0, 255)
    } else {
        Rgba::WHITE
    };
    text(pm, fonts, &label, at, size, ink);
}

fn effect(pm: &mut Pixmap, rect: crate::shape::RectF, pixelate: bool) {
    let (w, h) = (pm.width(), pm.height());
    let Some(r) = rect.to_pixels(w, h) else {
        return;
    };
    let buf = pm.data_mut();
    if pixelate {
        effects::pixelate(buf, w, r, effects::pixelate_block(r));
    } else {
        effects::blur(buf, w, r, effects::blur_radius(r));
    }
}

pub(crate) fn draw(pm: &mut Pixmap, shape: &Shape, fonts: Option<&Fonts>) {
    match shape {
        Shape::Arrow { from, to, style } => arrow(pm, *from, *to, *style),
        Shape::Rect { rect, style } => {
            let (a, b) = (rect.min, rect.max);
            let corners = [a, Pt::new(b.x, a.y), b, Pt::new(a.x, b.y), a];
            let sharp = Stroke {
                line_join: LineJoin::Miter,
                ..stroke(style.width)
            };
            let mut pb = PathBuilder::new();
            pb.move_to(a.x, a.y);
            corners[1..4].iter().for_each(|p| pb.line_to(p.x, p.y));
            pb.close();
            if let Some(path) = pb.finish() {
                pm.stroke_path(
                    &path,
                    &paint(style.color),
                    &sharp,
                    Transform::identity(),
                    None,
                );
            }
        }
        Shape::Pen { points, style } | Shape::Highlight { points, style } => {
            polyline(pm, points, *style)
        }
        Shape::Text {
            at,
            text: s,
            size,
            color,
        } => {
            if let Some(f) = fonts {
                text(pm, f, s, *at, *size, *color);
            }
        }
        Shape::Step {
            center,
            number,
            radius,
            color,
        } => step(pm, *center, *number, *radius, *color, fonts),
        Shape::Blur { rect } => effect(pm, *rect, false),
        Shape::Pixelate { rect } => effect(pm, *rect, true),
    }
}

#[cfg(test)]
#[path = "export_tests.rs"]
mod tests;
