//! Sliders and colour swatches of the SNAPR-018 Settings tabs. They keep egui's own behaviour
//! (keys, dragging, the colour pop-up) and are painted over in the mock-up's look.

use std::ops::RangeInclusive;

use egui::{emath::Numeric, pos2, vec2, Color32, CornerRadius, Rect, Response, Sense, Stroke};
use egui::{Mesh, Pos2, Shape, StrokeKind, TextureId, Vec2};

use crate::prefs_ui::rows::controls::{focus_ring, icons};
use crate::tokens;

const RAIL_W: f32 = 152.0;
const EDGE: Color32 = Color32::from_rgb(0x6E, 0x6C, 0x74);
/// The edge of a swatch, also seen round black on the dark window.
const SWATCH_EDGE: Color32 = Color32::from_rgb(0x45, 0x45, 0x4C);
const RADIUS: f32 = 7.0;

/// Adds a control that works but is not drawn; the caller paints it at the response's place.
pub fn unseen(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> Response) -> Response {
    ui.scope(|ui| {
        ui.set_opacity(0.0);
        add(ui)
    })
    .inner
}

/// A yellow slider with its number after it, which can also be typed or dragged.
pub fn level<T: Numeric>(
    ui: &mut egui::Ui,
    value: &mut T,
    range: RangeInclusive<T>,
    decimals: RangeInclusive<usize>,
    unit: &str,
) {
    let (low, high) = (range.start().to_f64(), range.end().to_f64());
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().slider_width = RAIL_W;
        // Rounds only what the user sets: a number typed into the file stays as it is.
        let slider = egui::Slider::new(value, range.clone())
            .show_value(false)
            .clamping(egui::SliderClamping::Edits)
            .max_decimals(*decimals.end());
        let resp = unseen(ui, |ui| ui.add(slider));
        let r = resp.rect;
        // egui keeps the knob this far from the ends.
        let ends = r.x_range().shrink(r.height() / 2.5);
        let part = ((value.to_f64() - low) / (high - low)).clamp(0.0, 1.0) as f32;
        let (x, y) = (ends.min + ends.span() * part, r.center().y);
        let rail = Rect::from_min_max(pos2(r.left() + 3.0, y - 4.0), pos2(r.right(), y + 4.0));
        let round = CornerRadius::same(4);
        let edge = Stroke::new(1.0_f32, EDGE);
        let well = tokens::CONTROL;
        ui.painter()
            .rect(rail, round, well, edge, StrokeKind::Inside);
        ui.painter()
            .rect_filled(rail.with_max_x(x), round, tokens::ACCENT);
        let grown = resp.hovered() || resp.dragged();
        ui.painter()
            .circle_filled(pos2(x, y), if grown { 8.0 } else { 7.5 }, tokens::ACCENT);
        if resp.has_focus() {
            let knob = Rect::from_center_size(pos2(x, y), vec2(16.0, 16.0));
            focus_ring(ui, knob, 10);
        }
    });
    number(ui, value, range, decimals, unit);
}

/// A number that can be typed or dragged: plain text until the pointer is on it.
pub fn number<T: Numeric>(
    ui: &mut egui::Ui,
    value: &mut T,
    range: RangeInclusive<T>,
    decimals: RangeInclusive<usize>,
    unit: &str,
) {
    let (low, high) = (range.start().to_f64(), range.end().to_f64());
    ui.scope(|ui| {
        let plain = &mut ui.visuals_mut().widgets.inactive;
        plain.weak_bg_fill = Color32::TRANSPARENT;
        plain.bg_stroke = Stroke::NONE;
        plain.fg_stroke.color = tokens::TEXT_2;
        ui.spacing_mut().button_padding = vec2(4.0, 1.0);
        ui.spacing_mut().interact_size = vec2(30.0, 22.0);
        let number = egui::DragValue::new(value)
            .range(range)
            .clamp_existing_to_range(false)
            .speed((high - low) / 200.0)
            .max_decimals(*decimals.end())
            .custom_formatter(|v, _| decimal_text(v, &decimals))
            .suffix(unit);
        ui.add(number);
    });
}

/// As few decimals as show `v`, within `decimals`: "4" and "2.5", but "0.50" for 2..=2.
fn decimal_text(v: f64, decimals: &RangeInclusive<usize>) -> String {
    let rounded = |places: usize| format!("{v:.places$}");
    let most = rounded(*decimals.end());
    decimals
        .clone()
        .map(rounded)
        .find(|text| text.parse::<f64>() == most.parse())
        .unwrap_or(most)
}

/// A colour that opens egui's colour picker.
pub fn color(ui: &mut egui::Ui, rgba: &mut [u8; 4], size: Vec2) -> Response {
    let [r, g, b, a] = *rgba;
    let mut now = Color32::from_rgba_unmultiplied(r, g, b, a);
    let resp = unseen(ui, |ui| {
        ui.spacing_mut().interact_size = size;
        ui.color_edit_button_srgba(&mut now)
    });
    if resp.changed() {
        *rgba = now.to_srgba_unmultiplied();
    }
    let r = Rect::from_center_size(resp.rect.center(), size);
    fill(ui, r, [now; 2], None);
    edge(ui, r, &resp, false);
    resp
}

/// A background to choose: a picture when there is one, otherwise two colours mixed.
pub fn picture_button(
    ui: &mut egui::Ui,
    size: Vec2,
    chosen: bool,
    colors: [Color32; 2],
    picture: Option<TextureId>,
    name: &str,
) -> Response {
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let kind = egui::WidgetType::RadioButton;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, chosen, name));
    fill(ui, r, colors, picture);
    edge(ui, r, &resp, chosen);
    resp.on_hover_text(name)
}

fn fill(ui: &egui::Ui, r: Rect, [from, to]: [Color32; 2], picture: Option<TextureId>) {
    if let Some(id) = picture {
        egui::Image::new((id, r.size()))
            .corner_radius(CornerRadius::same(RADIUS as u8))
            .paint_at(ui, r);
        return;
    }
    if from == to {
        ui.painter()
            .rect_filled(r, CornerRadius::same(RADIUS as u8), from);
        return;
    }
    let mix = |a: u8, b: u8, t: f32| (f32::from(a) + (f32::from(b) - f32::from(a)) * t) as u8;
    shaded(ui, r, RADIUS, |at| {
        let t = ((at.x - r.left()) / r.width() + (at.y - r.top()) / r.height()) / 2.0;
        let t = t.clamp(0.0, 1.0);
        let [red, green, blue] =
            [(from.r(), to.r()), (from.g(), to.g()), (from.b(), to.b())].map(|(a, b)| mix(a, b, t));
        Color32::from_rgb(red, green, blue)
    });
}

/// A rounded rectangle that is `color` at each point: a fan from its middle to its outline.
pub fn shaded(ui: &egui::Ui, r: Rect, radius: f32, color: impl Fn(Pos2) -> Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(r.center(), color(r.center()));
    let outline = icons::rounded(r, radius);
    for p in &outline {
        mesh.colored_vertex(*p, color(*p));
    }
    let count = outline.len() as u32;
    for i in 0..count {
        mesh.add_triangle(0, i + 1, (i + 1) % count + 1);
    }
    ui.painter().add(Shape::mesh(mesh));
}

fn edge(ui: &egui::Ui, r: Rect, resp: &Response, chosen: bool) {
    let round = CornerRadius::same(RADIUS as u8);
    let color = if resp.hovered() {
        tokens::TEXT_2
    } else {
        SWATCH_EDGE
    };
    let line = Stroke::new(1.0_f32, color);
    ui.painter().rect_stroke(r, round, line, StrokeKind::Inside);
    if chosen {
        let ring = Stroke::new(2.0_f32, tokens::ACCENT);
        let round = CornerRadius::same(RADIUS as u8 + 3);
        ui.painter()
            .rect_stroke(r.expand(2.0), round, ring, StrokeKind::Outside);
    }
    if resp.has_focus() {
        focus_ring(ui, r.expand(if chosen { 3.0 } else { 0.0 }), 9);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_show_no_needless_decimals() {
        assert_eq!(decimal_text(4.0, &(0..=1)), "4");
        assert_eq!(decimal_text(2.5, &(0..=1)), "2.5");
        assert_eq!(decimal_text(0.5, &(2..=2)), "0.50");
    }
}
