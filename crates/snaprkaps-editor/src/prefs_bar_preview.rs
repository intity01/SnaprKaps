//! The live picture on Settings > Capture: a sunset screen with the capture bar on it, drawn
//! from the settings as they are now.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Mesh, Painter, Pos2, Rect};
use egui::{Sense, Shape, Stroke, StrokeKind};
use snaprkaps_settings::BarOptions;

use crate::prefs_bridge::AppCandidate;
use crate::prefs_motion::glide;
use crate::prefs_pins::draw_icon;
use crate::prefs_ui::rows::controls::icons;
use crate::prefs_ui::rows::PICTURE_W;
use crate::tokens;

const SIZE: egui::Vec2 = vec2(PICTURE_W, 190.0);
const RADIUS: f32 = 13.0;
/// The mock-up's picture is drawn on 1600 x 900 and cut at the sides.
const SCALE: f32 = SIZE.y / 900.0;

const ITEM: f32 = 14.0;
const GAP: f32 = 6.0;
const PAD: f32 = 9.0;
const BAR_H: f32 = 26.0;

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
/// Stand-ins for apps that are not open now.
const APPS: [[u8; 3]; 6] = [
    [0x5B, 0xA3, 0xF5],
    [0xF2, 0xA1, 0x4E],
    [0x7F, 0xD1, 0x8B],
    [0x8F, 0xA6, 0xFF],
    [0xE5, 0x8B, 0xB5],
    [0x5C, 0xC7, 0xB2],
];

/// What stands on the bar, from left to right.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Line,
    Button,
    Chosen,
    App(usize),
}

fn items(bar: &BarOptions) -> Vec<Item> {
    let mut out = vec![Item::Chosen, Item::Button, Item::Button, Item::Line];
    let screens = if bar.merge_monitors { 1 } else { 3 };
    out.extend(std::iter::repeat_n(Item::Button, screens));
    if bar.max_apps > 0 {
        out.push(Item::Line);
        out.extend((0..usize::from(bar.max_apps)).map(Item::App));
    }
    out.extend([Item::Line, Item::Button]);
    out
}

pub fn show(ui: &mut egui::Ui, bar: &BarOptions, apps: &[&AppCandidate]) {
    let (r, _) = ui.allocate_exact_size(SIZE, Sense::hover());
    let p = ui.painter_at(r);
    sunset(&p, r);

    let (bar_top, hint_top) = if bar.bottom {
        (152.0, 129.0)
    } else {
        (12.0, 45.0)
    };
    let bar_top = glide(ui, "bar", bar_top);
    let hint_top = glide(ui, "hint", hint_top);
    let rect = Rect::from_center_size(
        pos2(r.center().x, r.top() + bar_top + BAR_H / 2.0),
        vec2(width(&items(bar)), BAR_H),
    );
    ui.scope(|ui| {
        ui.set_clip_rect(r.intersect(ui.clip_rect()));
        if bar.dim_idle {
            ui.set_opacity(0.6);
        }
        draw_bar(ui, rect, &items(bar), apps);
    });
    if bar.hint {
        hint(&p, pos2(r.center().x, r.top() + hint_top));
    }
    round_corners(&p, r);
}

fn width(items: &[Item]) -> f32 {
    let one = |i: &Item| if *i == Item::Line { 1.0 } else { ITEM };
    items.iter().map(one).sum::<f32>() + gap(items) * (items.len() as f32 - 1.0) + PAD * 2.0
}

/// A full bar stands closer so it stays inside the picture.
fn gap(items: &[Item]) -> f32 {
    [GAP, 3.5][usize::from(items.len() > 15)]
}

fn draw_bar(ui: &egui::Ui, r: Rect, items: &[Item], apps: &[&AppCandidate]) {
    let p = ui.painter();
    let round = CornerRadius::same(13);
    let shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    p.add(shadow.as_shape(r, round));
    p.rect_filled(r, round, Color32::from_rgba_unmultiplied(34, 29, 40, 222));
    let rim = Stroke::new(1.0_f32, Color32::from_rgb(0x8A, 0x74, 0x84));
    p.rect_stroke(r, round, rim, StrokeKind::Inside);

    let (mut x, y, gap) = (r.left() + PAD, r.center().y, gap(items));
    for item in items {
        let square = Rect::from_min_size(pos2(x, y - ITEM / 2.0), vec2(ITEM, ITEM));
        let fill = |c| p.rect_filled(square, CornerRadius::same(4), c);
        match item {
            Item::Line => {
                let line = Stroke::new(1.0_f32, Color32::from_rgb(0x6B, 0x60, 0x70));
                p.vline(x + 0.5, y - 7.0..=y + 7.0, line);
                x += 1.0 + gap;
                continue;
            }
            Item::Chosen => drop(fill(tokens::ACCENT)),
            Item::Button => drop(fill(tokens::TEXT)),
            Item::App(at) => match apps.get(*at) {
                Some(app) => draw_icon(ui, square, app),
                None => {
                    let [r, g, b] = APPS[at % APPS.len()];
                    fill(Color32::from_rgb(r, g, b));
                }
            },
        }
        x += ITEM + gap;
    }
}

fn hint(p: &Painter, top: Pos2) {
    let font = FontId::proportional(10.0);
    let text = "Enter capture \u{b7} Esc cancel".to_owned();
    let text = p.layout_no_wrap(text, font, tokens::TEXT);
    let size = vec2(text.size().x + 14.0, 16.0);
    let chip = Rect::from_min_size(top - vec2(size.x / 2.0, 0.0), size);
    let dark = Color32::from_rgba_unmultiplied(0x13, 0x13, 0x16, 0xE8);
    p.rect_filled(chip, CornerRadius::same(6), dark);
    let at = Align2::CENTER_CENTER.align_size_within_rect(text.size(), chip);
    p.galley(at.min, text, tokens::TEXT);
}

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

fn sunset(p: &Painter, r: Rect) {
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
fn round_corners(p: &Painter, r: Rect) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_preview_follows_the_apps_and_the_screens_button() {
        let count = |bar: &BarOptions, wanted: fn(&Item) -> bool| {
            items(bar).iter().filter(|i| wanted(i)).count()
        };
        let apps = |i: &Item| matches!(i, Item::App(_));
        let buttons = |i: &Item| *i == Item::Button;
        let mut bar = BarOptions {
            max_apps: 6,
            merge_monitors: false,
            ..Default::default()
        };
        assert_eq!((count(&bar, apps), count(&bar, buttons)), (6, 6));
        let wide = width(&items(&bar));
        bar.max_apps = 0;
        bar.merge_monitors = true;
        assert_eq!((count(&bar, apps), count(&bar, buttons)), (0, 4));
        assert!(width(&items(&bar)) < wide && wide <= SIZE.x);
    }
}
