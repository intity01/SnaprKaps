//! Drawing on top of the canvas with egui: the shape being dragged (before it is rendered
//! into the canvas), the selection outline and the crop.

use egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind};
use snaprkaps_annotate::shape::{Pt, RectF};
use snaprkaps_annotate::{Cut, Mask, Rgba, Shape};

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

/// The outline of `cut` in `r`, clockwise from the top left, and how many points each corner has.
fn outline(cut: Cut, r: Rect, scale: f32) -> (Vec<Pos2>, usize) {
    let radius = match cut {
        Cut::Rect => {
            return (
                vec![
                    r.left_top(),
                    r.right_top(),
                    r.right_bottom(),
                    r.left_bottom(),
                ],
                1,
            )
        }
        Cut::Rounded => {
            let radius = Cut::corner_radius(r.width() / scale, r.height() / scale) * scale;
            egui::vec2(radius, radius)
        }
        Cut::Ellipse | Cut::Circle => r.size() / 2.0,
    };
    let steps = (radius.max_elem() / 4.0).clamp(8.0, 64.0) as usize;
    let inner = r.shrink2(radius);
    let mut points = Vec::with_capacity(4 * (steps + 1));
    for (i, centre) in [
        inner.left_top(),
        inner.right_top(),
        inner.right_bottom(),
        inner.left_bottom(),
    ]
    .into_iter()
    .enumerate()
    {
        for step in 0..=steps {
            let angle = std::f32::consts::FRAC_PI_2 * (i as f32 + 2.0 + step as f32 / steps as f32);
            points.push(centre + egui::vec2(angle.cos(), angle.sin()) * radius);
        }
    }
    (points, steps + 1)
}

/// Dims everything outside `crop`, which is cut to `cut`, and draws its outline if `lined`.
pub fn crop(p: &Painter, m: Map, crop: RectF, mask: Mask, lined: bool) {
    let c = m.rect(crop);
    let all = m.rect;
    // As dark as the saved picture will be with the spotlight; lighter for what goes away.
    let dim = Color32::from_black_alpha(if mask.spotlight { 228 } else { 150 });
    let parts = [
        Rect::from_min_max(all.min, egui::pos2(all.max.x, c.min.y)),
        Rect::from_min_max(egui::pos2(all.min.x, c.max.y), all.max),
        Rect::from_min_max(egui::pos2(all.min.x, c.min.y), egui::pos2(c.min.x, c.max.y)),
        Rect::from_min_max(egui::pos2(c.max.x, c.min.y), egui::pos2(all.max.x, c.max.y)),
    ];
    // One mesh with shared edges, so no line shows where two parts meet.
    let mut mesh = egui::Mesh::default();
    for r in parts.map(|r| r.intersect(all)) {
        if r.is_positive() {
            mesh.add_colored_rect(r, dim);
        }
    }
    let (mut points, each) = outline(mask.cut, c, m.scale);
    if each > 1 {
        // Between the outline and each corner of its rectangle: a fan from that corner.
        let corners = [
            c.left_top(),
            c.right_top(),
            c.right_bottom(),
            c.left_bottom(),
        ];
        for (arc, corner) in points.chunks_exact(each).zip(corners) {
            let hub = mesh.vertices.len() as u32;
            mesh.colored_vertex(corner, dim);
            for (i, at) in arc.iter().enumerate() {
                mesh.colored_vertex(*at, dim);
                if i > 0 {
                    mesh.add_triangle(hub, hub + i as u32, hub + i as u32 + 1);
                }
            }
        }
    }
    p.with_clip_rect(all.intersect(p.clip_rect())).add(mesh);
    if lined {
        points.push(points[0]);
        let line = Stroke::new(1.0_f32, Color32::WHITE);
        p.extend(egui::Shape::dashed_line(&points, line, 4.0, 3.0));
    }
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
