//! Drawing on top of the canvas with egui: the shape being dragged (before it is rendered
//! into the canvas), the selection outline, the crop, and the tool icons.

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind};
use snaprkaps_annotate::shape::{Pt, RectF};
use snaprkaps_annotate::{Rgba, Shape, Tool};

/// Image pixels → screen points for a canvas drawn in `rect`.
#[derive(Clone, Copy)]
pub struct Map {
    pub rect: Rect,
    /// Screen points per image pixel.
    pub scale: f32,
}

impl Map {
    pub fn to_screen(self, p: Pt) -> Pos2 {
        self.rect.min + egui::vec2(p.x, p.y) * self.scale
    }

    pub fn to_image(self, p: Pos2) -> Pt {
        let v = (p - self.rect.min) / self.scale;
        Pt::new(v.x, v.y)
    }

    pub fn rect(self, r: RectF) -> Rect {
        Rect::from_min_max(self.to_screen(r.min), self.to_screen(r.max))
    }
}

pub fn color(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.0, c.1, c.2, c.3)
}

/// The live preview of a shape that is not rendered into the canvas yet.
pub fn preview(p: &Painter, m: Map, s: &Shape) {
    match s {
        Shape::Arrow { from, to, style } => {
            let (a, b) = (m.to_screen(*from), m.to_screen(*to));
            let w = style.width * m.scale;
            let len = (b - a).length();
            if len < 1.0 {
                return;
            }
            let dir = (b - a) / len;
            let head = (w * 3.5).max(10.0 * m.scale).min(len);
            let base = b - dir * head;
            let n = egui::vec2(-dir.y, dir.x) * head * 0.55;
            let c = color(style.color);
            p.line_segment([a, base], Stroke::new(w, c));
            p.add(egui::Shape::convex_polygon(
                vec![b, base + n, base - n],
                c,
                Stroke::NONE,
            ));
        }
        Shape::Rect { rect, style } => {
            let s = Stroke::new(style.width * m.scale, color(style.color));
            p.rect_stroke(m.rect(*rect), 0.0, s, StrokeKind::Middle);
        }
        Shape::Pen { points, style } | Shape::Highlight { points, style } => {
            let pts: Vec<Pos2> = points.iter().map(|q| m.to_screen(*q)).collect();
            let s = Stroke::new(style.width * m.scale, color(style.color));
            if pts.len() == 1 {
                p.circle_filled(pts[0], s.width / 2.0, s.color);
            } else {
                p.add(egui::Shape::line(pts, s));
            }
        }
        Shape::Blur { rect } | Shape::Pixelate { rect } => {
            let r = m.rect(*rect);
            p.rect_filled(r, 0.0, Color32::from_white_alpha(40));
            p.rect_stroke(
                r,
                0.0,
                Stroke::new(1.0_f32, Color32::WHITE),
                StrokeKind::Inside,
            );
        }
        Shape::Text { .. } | Shape::Step { .. } => {}
    }
}

fn dashed_rect(p: &Painter, r: Rect, c: Color32) {
    let pts = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    p.extend(egui::Shape::dashed_line(
        &pts,
        Stroke::new(1.0_f32, c),
        4.0,
        3.0,
    ));
}

pub fn selection(p: &Painter, m: Map, s: &Shape) {
    let r = m.rect(s.bounds()).expand(3.0);
    dashed_rect(p, r, crate::tokens::ACCENT);
}

/// Dims everything outside `crop`, and outlines it.
pub fn crop(p: &Painter, m: Map, crop: RectF) {
    let c = m.rect(crop);
    let all = m.rect;
    let dim = Color32::from_black_alpha(150);
    let parts = [
        Rect::from_min_max(all.min, egui::pos2(all.max.x, c.min.y)),
        Rect::from_min_max(egui::pos2(all.min.x, c.max.y), all.max),
        Rect::from_min_max(egui::pos2(all.min.x, c.min.y), egui::pos2(c.min.x, c.max.y)),
        Rect::from_min_max(egui::pos2(c.max.x, c.min.y), egui::pos2(all.max.x, c.max.y)),
    ];
    for r in parts {
        p.rect_filled(r.intersect(all), 0.0, dim);
    }
    dashed_rect(p, c, Color32::WHITE);
}

/// A small monoline icon for a tool, centred in `r`.
pub fn tool_icon(p: &Painter, r: Rect, tool: Tool, c: Color32) {
    let s = Stroke::new(1.6_f32, c);
    let k = r.width().min(r.height()) * 0.32;
    let o = r.center();
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    match tool {
        Tool::Select => {
            let pts = vec![
                at(-0.6, -1.0),
                at(0.7, 0.2),
                at(0.0, 0.3),
                at(0.4, 1.0),
                at(-0.6, -1.0),
            ];
            p.add(egui::Shape::line(pts, s));
        }
        Tool::Arrow => {
            p.line_segment([at(-0.9, 0.9), at(0.9, -0.9)], s);
            p.line_segment([at(0.9, -0.9), at(0.1, -0.9)], s);
            p.line_segment([at(0.9, -0.9), at(0.9, -0.1)], s);
        }
        Tool::Rect => {
            let r = Rect::from_two_pos(at(-1.0, -0.7), at(1.0, 0.7));
            p.rect_stroke(r, 1.0, s, StrokeKind::Middle);
        }
        Tool::Pen => {
            let pts = (0..=12)
                .map(|i| {
                    let t = i as f32 / 12.0;
                    at(-1.0 + 2.0 * t, (t * 6.3).sin() * 0.5)
                })
                .collect();
            p.add(egui::Shape::line(pts, s));
        }
        Tool::Highlight => {
            let band = Rect::from_two_pos(at(-1.0, -0.35), at(1.0, 0.35));
            p.rect_filled(band, 2.0, c.gamma_multiply(0.45));
        }
        Tool::Text => {
            p.line_segment([at(-0.8, -0.9), at(0.8, -0.9)], s);
            p.line_segment([at(0.0, -0.9), at(0.0, 0.9)], s);
        }
        Tool::Step => {
            p.circle_stroke(o, k, s);
            p.line_segment([at(-0.15, -0.45), at(0.1, -0.6)], s);
            p.line_segment([at(0.1, -0.6), at(0.1, 0.55)], s);
        }
        Tool::Blur => {
            for (x, y, a) in [
                (-0.6, -0.6, 0.9),
                (0.6, -0.6, 0.5),
                (-0.6, 0.6, 0.5),
                (0.6, 0.6, 0.25),
            ] {
                p.circle_filled(at(x, y), k * 0.42, c.gamma_multiply(a));
            }
        }
        Tool::Pixelate => {
            for (i, (x, y)) in [(-1.0, -1.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 0.0)]
                .iter()
                .enumerate()
            {
                let cell = Rect::from_min_size(at(*x, *y), egui::vec2(k, k));
                p.rect_filled(
                    cell.shrink(0.5),
                    0.0,
                    c.gamma_multiply(if i % 3 == 0 { 0.9 } else { 0.4 }),
                );
            }
        }
        Tool::Crop => {
            p.line_segment([at(-0.6, -1.0), at(-0.6, 0.6)], s);
            p.line_segment([at(-0.6, 0.6), at(1.0, 0.6)], s);
            p.line_segment([at(-1.0, -0.6), at(0.6, -0.6)], s);
            p.line_segment([at(0.6, -0.6), at(0.6, 1.0)], s);
        }
    }
}

/// Undo (a curved arrow that points left) or redo (right), centred in `r`.
pub fn history_icon(p: &Painter, r: Rect, redo: bool, c: Color32) {
    let k = r.width().min(r.height()) * 0.3;
    let (pts, side) = history_arc(r.center() + egui::vec2(0.0, k * 0.2), k, redo);
    let (tip, h) = (pts[0], k * 0.55);
    p.add(egui::Shape::line(pts, Stroke::new(1.6_f32, c)));
    for end in [
        egui::vec2(-side * h, -h * 0.2),
        egui::vec2(-side * h * 0.3, -h),
    ] {
        p.line_segment([tip, tip + end], Stroke::new(1.6_f32, c));
    }
}

/// The arc from the arrow's tip to its tail, and the side the tip is on (-1 = left).
fn history_arc(o: Pos2, k: f32, redo: bool) -> (Vec<Pos2>, f32) {
    let side = if redo { 1.0 } else { -1.0 };
    let at = |a: f32| o + egui::vec2(side * a.cos(), -a.sin()) * k;
    let pts = (0..=10).map(|i| at(i as f32 / 10.0 * 3.4)).collect();
    (pts, side)
}

/// Small squares on the handles of the selection or the crop.
pub fn handles(
    p: &Painter,
    m: Map,
    hs: &[(
        snaprkaps_annotate::handles::Handle,
        snaprkaps_annotate::shape::Pt,
    )],
) {
    for (_, at) in hs {
        let r = Rect::from_center_size(m.to_screen(*at), egui::vec2(8.0, 8.0));
        p.rect_filled(r, 1.5, Color32::WHITE);
        p.rect_stroke(
            r,
            1.5,
            Stroke::new(1.0_f32, crate::tokens::ACCENT),
            StrokeKind::Inside,
        );
    }
}

/// A short status message ("Copied", "Save failed: …") in a pill at the bottom of the canvas.
pub fn note(p: &Painter, area: Rect, msg: &str) {
    let font = egui::FontId::proportional(13.0);
    let g = p.layout(
        msg.to_string(),
        font,
        crate::tokens::TEXT,
        (area.width() - 48.0).max(80.0),
    );
    let size = g.size() + egui::vec2(24.0, 12.0);
    let r = Rect::from_center_size(
        egui::pos2(area.center().x, area.bottom() - 16.0 - size.y / 2.0),
        size,
    );
    p.rect_filled(
        r,
        size.y.min(24.0) / 2.0,
        Color32::from_rgba_unmultiplied(24, 24, 27, 235),
    );
    p.galley(r.min + egui::vec2(12.0, 6.0), g, crate::tokens::TEXT);
}

#[cfg(test)]
mod tests {
    use super::history_arc;

    #[test]
    fn undo_points_left_and_redo_points_right() {
        let o = egui::pos2(50.0, 50.0);
        assert!(history_arc(o, 10.0, false).0[0].x < o.x);
        assert!(history_arc(o, 10.0, true).0[0].x > o.x);
    }
}
