//! The sunset screen behind the capture bar in the picture on Settings > Capture.

use egui::{pos2, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

use super::SIZE;
use crate::prefs_ui::rows::controls::icons;
use crate::tokens;

const RADIUS: f32 = 13.0;
/// The mock-up's picture is drawn on 1600 x 900 and cut at the sides.
const SCALE: f32 = SIZE.y / 900.0;

const SKY: [(f32, [u8; 3]); 4] = [
    (0.0, [0x34, 0x29, 0x5C]),
    (0.38, [0x8C, 0x56, 0x88]),
    (0.62, [0xE8, 0x8F, 0x78]),
    (0.76, [0xFB, 0xD0, 0xA0]),
];
const WATER: [(f32, [u8; 3]); 3] = [
    (0.0, [0xE3, 0x9A, 0x83]),
    (0.4, [0x8D, 0x5F, 0x8D]),
    (1.0, [0x2F, 0x27, 0x50]),
];

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8)
}

fn color_at(stops: &[(f32, [u8; 3])], t: f32) -> [u8; 3] {
    let next = stops.iter().position(|(at, _)| *at >= t);
    match next {
        Some(0) => stops[0].1,
        Some(i) => {
            let ((a, from), (b, to)) = (stops[i - 1], stops[i]);
            mix(from, to, (t - a) / (b - a))
        }
        None => stops.last().map_or([0; 3], |s| s.1),
    }
}

/// Rows of solid colour steps: the renderer would mix two far colours in linear light.
fn gradient(p: &Painter, r: Rect, stops: &[(f32, [u8; 3])]) {
    let (mut mesh, steps) = (Mesh::default(), 48);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let [red, green, blue] = color_at(stops, t);
        let y = r.top() + r.height() * t;
        for x in [r.left(), r.right()] {
            mesh.colored_vertex(pos2(x, y), Color32::from_rgb(red, green, blue));
        }
    }
    for i in 0..steps {
        mesh.add_triangle(2 * i, 2 * i + 1, 2 * i + 2);
        mesh.add_triangle(2 * i + 1, 2 * i + 2, 2 * i + 3);
    }
    p.add(Shape::mesh(mesh));
}

pub fn sunset(p: &Painter, r: Rect) {
    let left = r.center().x - 800.0 * SCALE;
    let at = |x: f32, y: f32| pos2(left + x * SCALE, r.top() + y * SCALE);
    gradient(p, r, &SKY);
    let sun = Color32::from_rgb(0xFF, 0xF0, 0xCF);
    p.circle_filled(at(1010.0, 520.0), 62.0 * SCALE, sun);
    let hills = [
        (560.0, 70.0, 150.0, 1.0, [0xB9, 0x70, 0x8A]),
        (612.0, 62.0, 120.0, 3.4, [0x85, 0x4F, 0x80]),
        (650.0, 40.0, 170.0, 5.2, [0x55, 0x3A, 0x6C]),
    ];
    for hill in hills {
        ridge(p, r, at, hill);
    }
    let water = Rect::from_min_max(pos2(r.left(), at(0.0, 660.0).y), r.right_bottom());
    gradient(p, water, &WATER);
    for i in 0..26 {
        let n = i as f32;
        let (y, w) = (668.0 + n * 8.6, 190.0 - n * 4.0 + 46.0 * (n * 2.4).sin());
        let middle = 1010.0 + 16.0 * (n * 1.7).sin();
        let under = color_at(&WATER, (y - 660.0) / 240.0);
        let [red, green, blue] = mix(under, [0xFF, 0xE3, 0xB8], (0.6 - n * 0.018) * 0.64);
        let stroke = Stroke::new(1.0_f32, Color32::from_rgb(red, green, blue));
        p.hline(
            at(middle - w / 2.0, y).x..=at(middle + w / 2.0, y).x,
            at(0.0, y).y,
            stroke,
        );
    }
    ridge(p, r, at, (850.0, 34.0, 210.0, 2.2, [0x27, 0x1F, 0x40]));
}

/// A hill's outline from a few sines, filled down to the bottom of the picture.
fn ridge(
    p: &Painter,
    r: Rect,
    at: impl Fn(f32, f32) -> Pos2,
    (y, height, k, shift, color): (f32, f32, f32, f32, [u8; 3]),
) {
    let [red, green, blue] = color;
    let color = Color32::from_rgb(red, green, blue);
    let mut mesh = Mesh::default();
    for i in 0..=100 {
        let x = i as f32 * 16.0;
        let wave = 0.55 * (x / k + shift).sin()
            + 0.3 * (x / (k * 0.41) + shift * 2.3).sin()
            + 0.15 * (x / (k * 0.13) + shift * 5.0).sin();
        let top = at(x, y - height * wave);
        mesh.colored_vertex(top, color);
        mesh.colored_vertex(pos2(top.x, r.bottom()), color);
        if i > 0 {
            let n = 2 * i;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    p.add(Shape::mesh(mesh));
}

/// Cuts the corners off with the window's colour, then draws the picture's edge over the cut.
pub fn round_corners(p: &Painter, r: Rect) {
    let outline = icons::rounded(r, RADIUS);
    let corners = [
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
        r.right_top(),
    ];
    for (arc, corner) in outline.chunks(outline.len() / 4).zip(corners) {
        let mut mesh = Mesh::default();
        mesh.colored_vertex(corner, tokens::RAISED);
        for at in arc {
            mesh.colored_vertex(*at, tokens::RAISED);
        }
        for i in 1..arc.len() as u32 {
            mesh.add_triangle(0, i, i + 1);
        }
        p.add(Shape::mesh(mesh));
    }
    let edge = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 48));
    let round = CornerRadius::same(RADIUS as u8);
    p.rect_stroke(r, round, edge, StrokeKind::Inside);
}
