//! Miniature pieces of the two glass bars for the pictures in Settings. The shapes, places and
//! colours come from `snaprkaps_core`, which also feeds the real bars, so both stay alike.

use egui::{pos2, vec2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke};
use snaprkaps_core::a2::Rgb;
use snaprkaps_core::glass_icon::{Cmd, Icon};

use crate::prefs_ui::rows::controls::icons;
use crate::prefs_ui::titlebar;

pub const fn solid([r, g, b]: Rgb) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// The plate: dark glass that lets some of the picture through, lit along its edge.
pub fn plate(p: &Painter, r: Rect) {
    let round = CornerRadius::same((r.height() / 2.0) as u8);
    let shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    p.add(shadow.as_shape(r, round));
    let (top, bottom) = ([48.0, 45.0, 53.0, 196.0], [20.0, 19.0, 23.0, 214.0]);
    let outline = icons::rounded(r, r.height() / 2.0);
    let mut mesh = Mesh::default();
    for at in std::iter::once(r.center()).chain(outline) {
        let t = (at.y - r.top()) / r.height();
        let [red, green, blue, a] =
            std::array::from_fn(|i: usize| (top[i] + (bottom[i] - top[i]) * t) as u8);
        mesh.colored_vertex(at, Color32::from_rgba_unmultiplied(red, green, blue, a));
    }
    let n = mesh.vertices.len() as u32 - 1;
    for i in 0..n {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
    }
    p.add(Shape::mesh(mesh));
    let rim = Stroke::new(1.0_f32, Color32::from_white_alpha(72));
    p.rect_stroke(r, round, rim, egui::StrokeKind::Inside);
}

/// The groove the choices lie in.
pub fn groove(p: &Painter, r: Rect) {
    let round = CornerRadius::same((r.height() / 2.0) as u8);
    p.rect_filled(r, round, Color32::from_black_alpha(82));
}

/// The light key on the chosen one.
pub fn chosen(p: &Painter, r: Rect) {
    let round = CornerRadius::same((r.height() / 2.0) as u8);
    p.rect_filled(r, round, Color32::from_white_alpha(66));
}

pub fn line(p: &Painter, x: f32, middle: f32, height: f32) {
    let y = middle - height / 2.0..=middle + height / 2.0;
    p.vline(x, y, Stroke::new(1.0_f32, Color32::from_white_alpha(56)));
}

pub fn bear(ui: &egui::Ui, middle: Pos2, side: f32) {
    if let Some(logo) = titlebar::logo(ui.ctx()) {
        let at = Rect::from_center_size(middle, vec2(side, side));
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        ui.painter().image(logo.id(), at, uv, Color32::WHITE);
    }
}

/// One of the bars' own icons, `side` wide around `middle`.
pub fn icon(p: &Painter, middle: Pos2, side: f32, icon: Icon, color: Color32) {
    let s = side / 20.0;
    let corner = middle - vec2(side, side) / 2.0;
    let stroke = Stroke::new((1.5 * s).max(0.9), color);
    for (mut points, closed) in strokes(icon) {
        for at in &mut points {
            *at = corner + at.to_vec2() * s;
        }
        p.add(if closed {
            Shape::closed_line(points, stroke)
        } else {
            Shape::line(points, stroke)
        });
    }
}

/// The icon's lines on its 20 x 20 grid, with arcs cut into short steps.
fn strokes(icon: Icon) -> Vec<(Vec<Pos2>, bool)> {
    let mut out: Vec<(Vec<Pos2>, bool)> = Vec::new();
    for cmd in icon.lines() {
        if let Cmd::Move(x, y) = cmd {
            out.push((vec![pos2(x, y)], false));
            continue;
        }
        let Some((points, closed)) = out.last_mut() else {
            continue;
        };
        let from = points[points.len() - 1];
        match cmd {
            Cmd::Move(..) => {}
            Cmd::Line(x, y) => points.push(pos2(x, y)),
            Cmd::Arc {
                radius,
                large,
                clockwise,
                to,
            } => points.extend(arc(from, pos2(to.0, to.1), radius, large, clockwise)),
            Cmd::Close => *closed = true,
        }
    }
    out
}

/// Points after `from` on the arc to `to` (an SVG arc with one radius).
fn arc(from: Pos2, to: Pos2, radius: f32, large: bool, clockwise: bool) -> Vec<Pos2> {
    let half = (to - from) / 2.0;
    let radius = radius.max(half.length());
    let reach = (radius * radius - half.length_sq()).max(0.0).sqrt();
    let side = if large == clockwise { -1.0 } else { 1.0 };
    let center = from + half + vec2(-half.y, half.x).normalized() * reach * side;
    let (start, end) = ((from - center).angle(), (to - center).angle());
    let turn = if clockwise {
        (end - start).rem_euclid(std::f32::consts::TAU)
    } else {
        -(start - end).rem_euclid(std::f32::consts::TAU)
    };
    (1..=12)
        .map(|i| center + egui::Vec2::angled(start + turn * i as f32 / 12.0) * radius)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_picture_icons_stay_on_their_grid_and_arcs_end_where_they_should() {
        for icon in Icon::ALL {
            let strokes = strokes(icon);
            assert!(!strokes.is_empty(), "{icon:?}");
            for at in strokes.iter().flat_map(|(points, _)| points) {
                let on = |v: f32| (-0.1..=20.1).contains(&v);
                assert!(on(at.x) && on(at.y), "{icon:?} {at:?}");
            }
        }
        // The top of the microphone: a half circle that bulges upwards.
        let top = arc(pos2(7.5, 5.5), pos2(12.5, 5.5), 2.5, false, true);
        assert!(top[11].distance(pos2(12.5, 5.5)) < 0.01);
        assert!(top[5].distance(pos2(10.0, 3.0)) < 0.01, "{:?}", top[5]);
        // The sound wave: the middle of the arc lies to the right of its ends.
        let wave = arc(pos2(13.0, 7.0), pos2(13.0, 13.0), 4.0, false, true);
        assert!(wave[5].x > 14.0 && wave[5].x < 15.0, "{:?}", wave[5]);
    }
}
