//! The small live picture on Settings > Record: a region with crop marks, the recording bar
//! with the sound choices, and the chosen size and frame rate.

use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Sense, Shape, Stroke};
use snaprkaps_core::glass as look;
use snaprkaps_core::glass_icon::Icon;

use crate::prefs_ui::glass;
use crate::prefs_ui::rows::controls::icons;
use crate::tokens;

pub const SIZE: egui::Vec2 = vec2(250.0, 200.0);
const DUSK: [[f32; 3]; 2] = [[85.0, 105.0, 154.0], [151.0, 122.0, 166.0]];

pub fn show(ui: &mut egui::Ui, label: String, speaker: bool, mic: bool) {
    let (r, _) = ui.allocate_exact_size(SIZE, Sense::hover());
    let p = ui.painter_at(r);
    backdrop(&p, r);
    let area = Rect::from_min_size(r.min + vec2(30.0, 22.0), vec2(200.0, 104.0));
    crop_marks(&p, area);
    bar(ui, pos2(r.center().x, r.top() + 133.0), speaker, mic);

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

/// The recording bar before a recording, in miniature: the bear, area, format, sound,
/// microphone, Record and close. The chip below tells the size and rate.
fn bar(ui: &egui::Ui, center: egui::Pos2, speaker: bool, mic: bool) {
    let p = ui.painter();
    let r = Rect::from_center_size(center, vec2(236.0, 28.0));
    glass::plate(p, r);
    let y = r.center().y;
    let at = |x: f32| pos2(r.left() + x, y);
    glass::bear(ui, at(15.0), 12.0);
    let text = glass::solid(look::TEXT);
    glass::icon(p, at(33.0), 11.0, Icon::Region, text);
    for x in [45.0, 113.0, 152.0] {
        glass::line(p, r.left() + x, y, 11.0);
    }
    let track = Rect::from_center_size(at(79.0), vec2(56.0, 20.0));
    glass::groove(p, track);
    let key = Rect::from_min_size(track.min, vec2(28.0, 20.0));
    glass::chosen(p, key.shrink(1.5));
    for (x, name, color) in [
        (65.0, "MP4", text),
        (93.0, "GIF", glass::solid(look::TEXT_2)),
    ] {
        let font = FontId::proportional(8.5);
        p.text(at(x), Align2::CENTER_CENTER, name, font, color);
    }
    let sound = |on: bool, icons: [Icon; 2]| {
        let color = if on { look::ACCENT } else { look::OFF };
        (icons[usize::from(!on)], glass::solid(color))
    };
    let (icon, color) = sound(speaker, [Icon::Speaker, Icon::SpeakerOff]);
    glass::icon(p, at(124.0), 11.0, icon, color);
    let (icon, color) = sound(mic, [Icon::Mic, Icon::MicOff]);
    glass::icon(p, at(141.0), 11.0, icon, color);

    let pill = Rect::from_center_size(at(185.0), vec2(56.0, 21.0));
    p.rect_filled(pill, CornerRadius::same(10), tokens::ACCENT);
    p.circle_filled(at(166.0), 2.5, glass::solid(look::REC_DOT));
    let font = FontId::proportional(9.5);
    // Small dark text on yellow comes out thin here (linear blending); twice gives it body.
    for _ in 0..2 {
        p.text(
            at(172.0),
            Align2::LEFT_CENTER,
            "Record",
            font.clone(),
            tokens::ON_ACCENT,
        );
    }
    glass::icon(p, at(224.0), 10.0, Icon::Close, text);
}
