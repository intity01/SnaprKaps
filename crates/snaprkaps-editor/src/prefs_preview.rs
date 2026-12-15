//! The small live picture on Settings > Record: a region with crop marks, the recording bar
//! with the sound choices, and the chosen size and frame rate.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Sense, Shape, Stroke};

use crate::prefs_ui::rows::controls::icons::{self, Icon};
use crate::tokens;

pub const SIZE: egui::Vec2 = vec2(250.0, 200.0);
const DUSK: [[f32; 3]; 2] = [[85.0, 105.0, 154.0], [151.0, 122.0, 166.0]];

pub fn show(ui: &mut egui::Ui, label: String, speaker: bool, mic: bool) {
    let (r, _) = ui.allocate_exact_size(SIZE, Sense::hover());
    let p = ui.painter_at(r);
    backdrop(&p, r);
    let area = Rect::from_min_size(r.min + vec2(30.0, 22.0), vec2(200.0, 104.0));
    crop_marks(&p, area);
    bar(&p, pos2(r.center().x, r.top() + 133.0), speaker, mic);

    let text = p.layout_no_wrap(label, FontId::monospace(11.5), Color32::WHITE);
    let at = r.right_bottom() - vec2(15.0, 10.0) - text.size();
    let chip = Rect::from_min_size(at, text.size()).expand2(vec2(7.0, 2.0));
    p.rect_filled(
        chip,
        CornerRadius::same(5),
        Color32::from_rgb(0x1E, 0x1D, 0x27),
    );
    p.galley(at, text, Color32::WHITE);
}

/// A dusk gradient from the top left to the bottom right, inside a lighter 3 px rim.
fn backdrop(p: &egui::Painter, r: Rect) {
    let dusk = |at: egui::Pos2, lift: f32| {
        let t = ((at.x - r.left()) / r.width() + (at.y - r.top()) / r.height()) / 2.0;
        let [a, b] = DUSK;
        let mix = |i: usize| {
            let c = a[i] + (b[i] - a[i]) * t;
            (c + (255.0 - c) * lift) as u8
        };
        Color32::from_rgb(mix(0), mix(1), mix(2))
    };
    for (rect, radius, lift) in [(r, 10.0, 0.16), (r.shrink(3.0), 7.0, 0.0)] {
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(rect.center(), dusk(rect.center(), lift));
        let edge = icons::rounded(rect, radius);
        let n = edge.len() as u32;
        for at in edge {
            mesh.colored_vertex(at, dusk(at, lift));
        }
        for i in 0..n {
            mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
        }
        p.add(Shape::mesh(mesh));
    }
}

fn crop_marks(p: &egui::Painter, area: Rect) {
    let thin = Stroke::new(1.0_f32, Color32::from_rgb(0xC6, 0xA4, 0x66));
    p.rect_stroke(area, 0.0, thin, egui::StrokeKind::Outside);
    let thick = Stroke::new(3.0_f32, tokens::ACCENT);
    let r = area.expand(1.5);
    for (corner, x, y) in [
        (r.left_top(), 1.0, 1.0),
        (r.right_top(), -1.0, 1.0),
        (r.right_bottom(), -1.0, -1.0),
        (r.left_bottom(), 1.0, -1.0),
    ] {
        let mark = vec![
            corner + vec2(18.0 * x, 0.0),
            corner,
            corner + vec2(0.0, 18.0 * y),
        ];
        p.add(Shape::line(mark, thick));
    }
}

/// The recording bar in miniature: area, sound, microphone and Record.
fn bar(p: &egui::Painter, center: egui::Pos2, speaker: bool, mic: bool) {
    let r = Rect::from_center_size(center, vec2(192.0, 38.0));
    let round = CornerRadius::same(19);
    p.rect_filled(r, round, Color32::from_rgb(0x45, 0x43, 0x4E));
    let core = Color32::from_rgb(0x22, 0x21, 0x28);
    p.rect_filled(r.shrink(2.5), round, core);
    let line = Stroke::new(1.0_f32, Color32::from_rgb(0x45, 0x43, 0x4E));
    let (left, y) = (r.left(), r.center().y);
    for x in [41.0, 114.0] {
        p.vline(left + x, y - 8.0..=y + 8.0, line);
    }
    for (x, icon, on) in [
        (21.0, Icon::Region, true),
        (62.0, Icon::Speaker, speaker),
        (93.0, Icon::Mic, mic),
    ] {
        let at = Rect::from_center_size(pos2(left + x, y), vec2(16.0, 16.0));
        icons::draw(p, at, icon, !on, tokens::TEXT);
    }
    let pill = Rect::from_min_max(
        pos2(left + 121.0, y - 14.0),
        pos2(r.right() - 5.0, y + 14.0),
    );
    p.rect_filled(pill, CornerRadius::same(14), tokens::ACCENT);
    let dot = pos2(pill.left() + 12.0, y);
    p.circle_filled(dot, 3.5, Color32::from_rgb(0xC2, 0x2E, 0x1E));
    let font = FontId::proportional(11.5);
    let at = pos2(pill.left() + 19.0, y);
    // Small dark text on yellow comes out thin here (linear blending); twice gives it body.
    for _ in 0..2 {
        p.text(
            at,
            Align2::LEFT_CENTER,
            "Record",
            font.clone(),
            tokens::ON_ACCENT,
        );
    }
}
