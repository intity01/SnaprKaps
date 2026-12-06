//! Clean 1.6 px monoline vector icons and reusable Direction A2 icon buttons.

use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::tokens::{ACCENT, ACCENT_HOVER, ON_ACCENT, PLATE, RAISED, TEXT};

fn stroke_box(r: Rect, frac: f32) -> (Pos2, f32) {
    (r.center(), r.width().min(r.height()) * frac)
}

/// Reusable Direction A2 rounded icon button (`active` -> yellow accent fill).
pub fn icon_button(
    ui: &mut Ui,
    size: Vec2,
    active: bool,
    draw: impl FnOnce(&Painter, Rect, Color32),
) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = match (active, resp.hovered()) {
        (true, false) => ACCENT,
        (true, true) => ACCENT_HOVER,
        (false, false) => RAISED,
        (false, true) => PLATE,
    };
    let fg = if active { ON_ACCENT } else { TEXT };
    ui.painter().rect_filled(r, CornerRadius::same(8), bg);
    draw(ui.painter(), r, fg);
    resp
}

/// Scan corners + two text lines (matches Capture Bar OCR icon).
pub fn ocr(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.32);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        p.add(egui::Shape::line(
            vec![
                at(0.9 * sx, 0.42 * sy),
                at(0.9 * sx, 0.9 * sy),
                at(0.42 * sx, 0.9 * sy),
            ],
            s,
        ));
    }
    p.line_segment([at(-0.48, -0.22), at(0.48, -0.22)], s);
    p.line_segment([at(-0.48, 0.24), at(0.24, 0.24)], s);
}

/// Floppy disk glyph for Save.
pub fn save(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.31);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    let body = vec![
        at(-0.85, -0.85),
        at(0.45, -0.85),
        at(0.85, -0.45),
        at(0.85, 0.85),
        at(-0.85, 0.85),
        at(-0.85, -0.85),
    ];
    p.add(egui::Shape::line(body, s));
    p.rect_stroke(
        Rect::from_two_pos(at(-0.42, -0.85), at(0.32, -0.32)),
        0.0,
        s,
        StrokeKind::Middle,
    );
    p.rect_stroke(
        Rect::from_two_pos(at(-0.48, 0.18), at(0.48, 0.85)),
        0.0,
        s,
        StrokeKind::Middle,
    );
}

/// Two overlapping sheets for Copy.
pub fn copy(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.rect_stroke(
        Rect::from_two_pos(at(-0.80, -0.30), at(0.32, 0.90)),
        1.5,
        s,
        StrokeKind::Middle,
    );
    p.add(egui::Shape::line(
        vec![
            at(-0.32, -0.58),
            at(-0.32, -0.90),
            at(0.80, -0.90),
            at(0.80, 0.35),
            at(0.55, 0.35),
        ],
        s,
    ));
}

/// Eye glyph for Output Preview.
pub fn eye(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.33);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    let top: Vec<Pos2> = (0..=10)
        .map(|i| {
            let x = -1.0 + 2.0 * (i as f32 / 10.0);
            at(x, -(1.0 - x * x) * 0.58)
        })
        .collect();
    let bot: Vec<Pos2> = (0..=10)
        .map(|i| {
            let x = 1.0 - 2.0 * (i as f32 / 10.0);
            at(x, (1.0 - x * x) * 0.58)
        })
        .collect();
    p.add(egui::Shape::line(top, s));
    p.add(egui::Shape::line(bot, s));
    p.circle_stroke(o, k * 0.32, s);
}

/// Framed card glyph for Frame panel toggle.
pub fn frame(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.32);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.rect_stroke(
        Rect::from_two_pos(at(-0.92, -0.76), at(0.92, 0.76)),
        2.0,
        s,
        StrokeKind::Middle,
    );
    p.rect_stroke(
        Rect::from_two_pos(at(-0.46, -0.38), at(0.46, 0.38)),
        1.0,
        Stroke::new(1.3_f32, c),
        StrokeKind::Middle,
    );
}

/// Diagonal outward arrows for Expand / Inspect Output.
pub fn expand(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.line_segment([at(0.18, -0.18), at(0.86, -0.86)], s);
    p.add(egui::Shape::line(
        vec![at(0.28, -0.86), at(0.86, -0.86), at(0.86, -0.28)],
        s,
    ));
    p.line_segment([at(-0.18, 0.18), at(-0.86, 0.86)], s);
    p.add(egui::Shape::line(
        vec![at(-0.86, 0.28), at(-0.86, 0.86), at(-0.28, 0.86)],
        s,
    ));
}

/// Left-pointing arrow for Back to Edit.
pub fn back(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.line_segment([at(0.82, 0.0), at(-0.78, 0.0)], s);
    p.add(egui::Shape::line(
        vec![at(-0.20, -0.58), at(-0.78, 0.0), at(-0.20, 0.58)],
        s,
    ));
}

/// Fit-to-view brackets.
pub fn fit(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        p.add(egui::Shape::line(
            vec![
                at(0.86 * sx, 0.36 * sy),
                at(0.86 * sx, 0.86 * sy),
                at(0.36 * sx, 0.86 * sy),
            ],
            s,
        ));
    }
    p.rect_stroke(
        Rect::from_two_pos(at(-0.34, -0.26), at(0.34, 0.26)),
        1.0,
        Stroke::new(1.2_f32, c),
        StrokeKind::Middle,
    );
}

/// Dotted halftone grid for Blur background swatch.
pub fn blur(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    for (x, y, rad, a) in [
        (0.0, 0.0, 0.28, 0.95),
        (-0.62, 0.0, 0.20, 0.65),
        (0.62, 0.0, 0.20, 0.65),
        (0.0, -0.62, 0.20, 0.65),
        (0.0, 0.62, 0.20, 0.65),
        (-0.56, -0.56, 0.14, 0.35),
        (0.56, -0.56, 0.14, 0.35),
        (-0.56, 0.56, 0.14, 0.35),
        (0.56, 0.56, 0.14, 0.35),
    ] {
        p.circle_filled(at(x, y), k * rad, c.gamma_multiply(a));
    }
}

/// Picture frame + mountain + sun glyph for Background Image swatch.
pub fn image(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let s = Stroke::new(1.5_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.rect_stroke(
        Rect::from_two_pos(at(-0.88, -0.74), at(0.88, 0.74)),
        1.5,
        s,
        StrokeKind::Middle,
    );
    p.add(egui::Shape::line(
        vec![
            at(-0.74, 0.52),
            at(-0.22, -0.06),
            at(0.18, 0.32),
            at(0.46, 0.04),
            at(0.76, 0.52),
        ],
        s,
    ));
    p.circle_filled(at(0.36, -0.34), k * 0.17, c);
}

/// Crisp `×` stroke for Close buttons.
pub fn close(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.24);
    let s = Stroke::new(1.6_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.line_segment([at(-0.7, -0.7), at(0.7, 0.7)], s);
    p.line_segment([at(0.7, -0.7), at(-0.7, 0.7)], s);
}

/// Folder glyph for Reveal in Explorer.
pub fn folder(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    let pts = vec![
        at(-0.85, -0.65),
        at(-0.15, -0.65),
        at(0.05, -0.40),
        at(0.85, -0.40),
        at(0.85, 0.68),
        at(-0.85, 0.68),
        at(-0.85, -0.65),
    ];
    p.add(egui::Shape::line(pts, Stroke::new(1.5_f32, c)));
}

/// Trash bin glyph for Recycle Bin actions.
pub fn trash(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.30);
    let s = Stroke::new(1.5_f32, c);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.line_segment([at(-0.75, -0.52), at(0.75, -0.52)], s);
    p.line_segment([at(-0.28, -0.78), at(0.28, -0.78)], s);
    let body = vec![
        at(-0.56, -0.52),
        at(-0.46, 0.75),
        at(0.46, 0.75),
        at(0.56, -0.52),
    ];
    p.add(egui::Shape::line(body, s));
}

/// Play triangle glyph for MP4 recording cards.
pub fn play(p: &Painter, r: Rect, c: Color32) {
    let (o, k) = stroke_box(r, 0.32);
    let at = |x: f32, y: f32| o + egui::vec2(x, y) * k;
    p.add(egui::Shape::convex_polygon(
        vec![at(-0.35, -0.62), at(0.68, 0.0), at(-0.35, 0.62)],
        c,
        Stroke::NONE,
    ));
}
