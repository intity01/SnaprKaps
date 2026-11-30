//! Direction A2 design tokens (`tasks/SNAPR-005.tokens.json`, accent #7AA7FF on #18181B).

use egui::epaint::Shadow;
use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

pub const GROUND: Color32 = Color32::from_rgb(0x18, 0x18, 0x1B);
pub const RAISED: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x23);
pub const PLATE: Color32 = Color32::from_rgb(0x29, 0x29, 0x2E);
pub const CONTROL: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x33);
pub const CONTROL_LINE: Color32 = Color32::from_rgb(0x3C, 0x3C, 0x42);
pub const ACTIVE: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x40);
pub const WELL: Color32 = Color32::from_rgb(0x14, 0x14, 0x16);
pub const LINE: Color32 = Color32::from_rgb(0x2C, 0x2C, 0x31);
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x36, 0x36, 0x3C);

pub const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE3, 0xDC);
pub const TEXT_2: Color32 = Color32::from_rgb(0xC4, 0xC1, 0xBA);
pub const MUTED: Color32 = Color32::from_rgb(0x9C, 0x99, 0x91);

pub const ACCENT: Color32 = Color32::from_rgb(0x7A, 0xA7, 0xFF);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0x8D, 0xB4, 0xFF);
pub const ACCENT_PRESSED: Color32 = Color32::from_rgb(0x6A, 0x98, 0xF0);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1C);

pub const ERROR: Color32 = Color32::from_rgb(0xFF, 0x7A, 0x66);
pub const WARN: Color32 = Color32::from_rgb(0xF5, 0xB8, 0x51);
pub const OK: Color32 = Color32::from_rgb(0x6C, 0xD9, 0x9A);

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
