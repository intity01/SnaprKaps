//! Direction A2 design tokens (`tasks/SNAPR-005.tokens.json`, bear-yellow accent #FFC93C on #18181B).

use egui::epaint::Shadow;
use egui::{Color32, CornerRadius, Stroke, Style, Visuals};
use snaprkaps_core::a2;

const fn rgb([r, g, b]: a2::Rgb) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const GROUND: Color32 = rgb(a2::GROUND);
pub const RAISED: Color32 = rgb(a2::RAISED);
pub const PLATE: Color32 = rgb(a2::PLATE);
pub const CONTROL: Color32 = rgb(a2::CONTROL);
pub const CONTROL_LINE: Color32 = rgb(a2::CONTROL_LINE);
pub const ACTIVE: Color32 = rgb(a2::ACTIVE);
pub const WELL: Color32 = rgb(a2::WELL);
pub const LINE: Color32 = rgb(a2::LINE);
pub const LINE_STRONG: Color32 = rgb(a2::LINE_STRONG);

pub const TEXT: Color32 = rgb(a2::TEXT);
pub const TEXT_2: Color32 = rgb(a2::TEXT_2);
pub const MUTED: Color32 = rgb(a2::MUTED);

pub const ACCENT: Color32 = rgb(a2::ACCENT);
pub const ACCENT_HOVER: Color32 = rgb(a2::ACCENT_HOVER);
pub const ACCENT_PRESSED: Color32 = rgb(a2::ACCENT_PRESSED);
pub const ON_ACCENT: Color32 = rgb(a2::ON_ACCENT);

pub const ERROR: Color32 = rgb(a2::ERROR);
pub const WARN: Color32 = rgb(a2::WARN);
pub const OK: Color32 = rgb(a2::OK);

/// Applies Direction A2 graphite theme on top of `phantom_kit` baseline spacing/radii.
pub fn apply_a2(ctx: &egui::Context) {
    phantom_kit::theme::apply_theme(ctx);
    let mut style: Style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);

    let mut v = Visuals::dark();
    v.window_fill = RAISED;
    v.panel_fill = GROUND;
    v.faint_bg_color = WELL;
    v.extreme_bg_color = WELL;
    // No override colour: it would also paint selected labels light on the light accent.
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0_f32, ON_ACCENT);
    v.window_stroke = Stroke::new(1.0_f32, LINE_STRONG);
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;

    let r = CornerRadius::same(6);
    v.widgets.noninteractive.bg_fill = RAISED;
    v.widgets.noninteractive.weak_bg_fill = PLATE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.noninteractive.corner_radius = r;

    v.widgets.inactive.bg_fill = CONTROL;
    v.widgets.inactive.weak_bg_fill = CONTROL;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, CONTROL_LINE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = r;

    v.widgets.hovered.bg_fill = ACTIVE;
    v.widgets.hovered.weak_bg_fill = ACTIVE;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.hovered.corner_radius = r;

    // egui also takes the colour of "strong" text from the pressed state, so it has to stay
    // readable on the dark background.
    v.widgets.active.bg_fill = PLATE;
    v.widgets.active.weak_bg_fill = PLATE;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_PRESSED);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.active.corner_radius = r;

    v.widgets.open.bg_fill = PLATE;
    v.widgets.open.weak_bg_fill = PLATE;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT);
    v.widgets.open.corner_radius = r;

    style.visuals = v;
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(RAISED)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(14))
}

pub fn accent_button(text: impl Into<String>) -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new(text.into()).color(ON_ACCENT).strong())
        .fill(ACCENT)
        .stroke(Stroke::new(1.0_f32, ACCENT_HOVER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_and_selected_labels_can_be_read() {
        let ctx = egui::Context::default();
        apply_a2(&ctx);
        let v = ctx.style().visuals.clone();
        assert_eq!(v.strong_text_color(), TEXT);
        assert_eq!(v.text_color(), TEXT);
        assert_eq!(v.override_text_color, None);
        assert_eq!(v.selection.stroke.color, ON_ACCENT);
        assert_ne!(v.selection.stroke.color, v.selection.bg_fill);
    }
}
