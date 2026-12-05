//! Drawing primitives for live recording annotations (`tiny-skia`).

use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform,
};

use crate::ink::LASER_TTL_MS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct LaserPoint {
    pub x: f32,
    pub y: f32,
    pub t_ms: u64,
}

#[derive(Clone, Debug)]
pub(crate) enum InkShape {
    Pen {
        pts: Vec<Pt>,
        color: [u8; 4],
        width: f32,
    },
    Arrow {
        start: Pt,
        end: Pt,
        color: [u8; 4],
        width: f32,
    },
    Rect {
        start: Pt,
        end: Pt,
        color: [u8; 4],
        width: f32,
    },
}

fn make_paint(c: [u8; 4]) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c[0], c[1], c[2], c[3]));
    p.anti_alias = true;
    p
}

fn round_stroke(width: f32) -> Stroke {
    Stroke {
        width: width.max(0.5),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    }
}

pub(crate) fn draw_shape(pm: &mut Pixmap, shape: &InkShape) {
    match shape {
        InkShape::Pen { pts, color, width } => {
            let Some((first, rest)) = pts.split_first() else {
                return;
            };
            let mut pb = PathBuilder::new();
            pb.move_to(first.x, first.y);
            if rest.is_empty() {
                pb.line_to(first.x + 0.1, first.y);
            }
            for p in rest {
                pb.line_to(p.x, p.y);
            }
            if let Some(path) = pb.finish() {
                pm.stroke_path(
                    &path,
                    &make_paint(*color),
                    &round_stroke(*width),
                    Transform::identity(),
                    None,
                );
            }
        }
        InkShape::Arrow {
            start,
            end,
            color,
            width,
        } => {
            let (dx, dy) = (end.x - start.x, end.y - start.y);
            let len = dx.hypot(dy);
            if len < 2.0 {
                return;
            }
            let head = (width * 4.2).clamp(11.0, len * 0.45);
            let (ux, uy) = (dx / len, dy / len);
            let bx = end.x - ux * head * 0.72;
            let by = end.y - uy * head * 0.72;
            let mut pb = PathBuilder::new();
            pb.move_to(start.x, start.y);
            pb.line_to(bx, by);
            if let Some(path) = pb.finish() {
                pm.stroke_path(
                    &path,
                    &make_paint(*color),
                    &round_stroke(*width),
                    Transform::identity(),
                    None,
                );
            }
            let wing = head * 0.5;
            let mut hb = PathBuilder::new();
            hb.move_to(end.x, end.y);
            hb.line_to(end.x - ux * head - uy * wing, end.y - uy * head + ux * wing);
            hb.line_to(end.x - ux * head + uy * wing, end.y - uy * head - ux * wing);
            hb.close();
            if let Some(path) = hb.finish() {
                pm.fill_path(
                    &path,
                    &make_paint(*color),
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
            }
        }
        InkShape::Rect {
            start,
            end,
            color,
            width,
        } => {
            let l = start.x.min(end.x);
            let t = start.y.min(end.y);
            let w = (start.x - end.x).abs();
            let h = (start.y - end.y).abs();
            if let Some(rect) = Rect::from_xywh(l, t, w.max(1.0), h.max(1.0)) {
                let path = PathBuilder::from_rect(rect);
                pm.stroke_path(
                    &path,
                    &make_paint(*color),
                    &round_stroke(*width),
                    Transform::identity(),
                    None,
                );
            }
        }
    }
}

pub(crate) fn draw_laser(pm: &mut Pixmap, trail: &[LaserPoint], now_ms: u64) {
    if trail.is_empty() {
        return;
    }
    for win in trail.windows(2) {
        let (a, b) = (win[0], win[1]);
        let age = now_ms.saturating_sub(b.t_ms);
        if age >= LASER_TTL_MS {
            continue;
        }
        let fade = 1.0 - (age as f32 / LASER_TTL_MS as f32);
        let alpha = (fade * fade * 235.0) as u8;
        if alpha == 0 {
            continue;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(a.x, a.y);
        pb.line_to(b.x, b.y);
        if let Some(path) = pb.finish() {
            pm.stroke_path(
                &path,
                &make_paint([255, 59, 48, alpha]),
                &round_stroke(7.0 * fade + 1.5),
                Transform::identity(),
                None,
            );
            pm.stroke_path(
                &path,
                &make_paint([255, 240, 220, alpha]),
                &round_stroke(2.5 * fade + 0.5),
                Transform::identity(),
                None,
            );
        }
    }
}
