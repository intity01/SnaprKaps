//! Rendering one area of the canvas again, for when shapes under or among others changed
//! (a shape moved, resized, recoloured, deleted, or an undo). The area is set back to the
//! image in a full-size scratch pixmap, every shape that reaches it is drawn there again at
//! its own coordinates, and only the area is copied to the canvas. Drawing in a smaller,
//! shifted pixmap would be cheaper but is not exact: tiny-skia's anti-aliasing depends on
//! where a shape is, by a few levels. A blur or pixelate reads every pixel of its own
//! rectangle, so one that touches the area grows the area to hold all of it; pixels outside
//! the area in the scratch pixmap are stale and never copied.

use tiny_skia::Pixmap;

use crate::export::draw;
use crate::image::Image;
use crate::shape::Shape;
use crate::text::Fonts;

/// An area in whole image pixels: `x0, y0, x1, y1` (end exclusive).
pub type Area = (u32, u32, u32, u32);

/// Pixels a shape can touch beyond its [`Shape::bounds`] (arrow heads, round caps,
/// anti-aliasing). `None`: its bounds are only an estimate (text).
pub fn margin(shape: &Shape) -> Option<f32> {
    match shape {
        Shape::Text { .. } => None,
        Shape::Arrow { style, .. }
        | Shape::Rect { style, .. }
        | Shape::Pen { style, .. }
        | Shape::Highlight { style, .. } => Some((style.width * 4.0).max(12.0) + 2.0),
        _ => Some(2.0),
    }
}

/// Bounds plus margin of a shape, as whole pixels clamped to `w × h`; `None` for text.
/// Empty areas (`x0 == x1`) are possible for shapes off the image.
pub fn reach(shape: &Shape, w: u32, h: u32) -> Option<Area> {
    let b = shape.bounds().expand(margin(shape)?);
    let cx = |v: f32| v.clamp(0.0, w as f32);
    let cy = |v: f32| v.clamp(0.0, h as f32);
    let (x0, y0) = (cx(b.min.x.floor()) as u32, cy(b.min.y.floor()) as u32);
    let (x1, y1) = (cx(b.max.x.ceil()) as u32, cy(b.max.y.ceil()) as u32);
    Some((x0, y0, x1.max(x0), y1.max(y0)))
}

fn empty(a: Area) -> bool {
    a.2 <= a.0 || a.3 <= a.1
}

fn union(a: Option<Area>, b: Area) -> Option<Area> {
    if empty(b) {
        return a;
    }
    Some(match a {
        None => b,
        Some(a) => (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)),
    })
}

fn overlaps(a: Area, b: Area) -> bool {
    !empty(a) && !empty(b) && a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

/// The area to render again when `changed` shapes (old and new versions) differ, with
/// `shapes` the new list; `None` when one of them is text (render everything) and
/// `Some(None)` when none of them reaches the image.
pub fn area(changed: &[&Shape], shapes: &[Shape], w: u32, h: u32) -> Option<Option<Area>> {
    let mut a = None;
    for s in changed {
        a = union(a, reach(s, w, h)?);
    }
    let Some(mut a) = a else { return Some(None) };
    // Grow the area until every effect it touches lies wholly inside it.
    loop {
        let before = a;
        for s in shapes {
            if let Shape::Blur { rect } | Shape::Pixelate { rect } = s {
                if let Some((x, y, rw, rh)) = rect.to_pixels(w, h) {
                    let r = (x, y, x + rw, y + rh);
                    if overlaps(a, r) {
                        a = union(Some(a), r).expect("r is not empty");
                    }
                }
            }
        }
        if a == before {
            return Some(Some(a));
        }
    }
}

/// Renders `shapes` over `base` again inside `a` of `pm`, drawing in `scratch` (the size of
/// `pm`; its pixels outside `a` are left stale).
pub fn repaint(
    pm: &mut Pixmap,
    scratch: &mut Pixmap,
    base: &Image,
    shapes: &[Shape],
    fonts: Option<&Fonts>,
    a: Area,
) {
    let (x0, y0, x1, y1) = a;
    let stride = base.width as usize * 4;
    let (from, len) = (x0 as usize * 4, (x1 - x0) as usize * 4);
    let rows = |y: u32| y as usize * stride + from..y as usize * stride + from + len;
    for y in y0..y1 {
        let out = &mut scratch.data_mut()[rows(y)];
        out.copy_from_slice(&base.data[rows(y)]);
        for px in out.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 0xFF;
        }
    }
    let (w, h) = (base.width, base.height);
    for s in shapes {
        if reach(s, w, h).is_none_or(|r| overlaps(r, a)) {
            draw(scratch, s, fonts);
        }
    }
    for y in y0..y1 {
        pm.data_mut()[rows(y)].copy_from_slice(&scratch.data()[rows(y)]);
    }
}
