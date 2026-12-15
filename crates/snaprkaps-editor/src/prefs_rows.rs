//! The pieces every Settings section is built from: full-width cards, "Label:" rows with the
//! label right-aligned in one column, segmented choices and square check boxes (SNAPR-017).

use std::path::PathBuf;

use egui::{pos2, vec2, Color32, CornerRadius, Margin, RichText, Sense, Shape, Stroke, StrokeKind};

use windows::Win32::Foundation::HWND;

use crate::{dialogs, tokens};

/// Width of the label column (tokens: settings.label_column_px).
const LABEL_W: f32 = 140.0;
const ROW_H: f32 = 24.0;
/// The chosen segment: lighter than the well it sits in, with accent text.
const SEGMENT_ON: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x40);

/// Choices inside the Settings window are accent text on a lighter segment, not yellow blocks.
pub fn quiet_selection(ui: &mut egui::Ui) {
    let v = ui.visuals_mut();
    v.selection.bg_fill = SEGMENT_ON;
    v.selection.stroke = Stroke::new(1.0_f32, tokens::ACCENT);
}

/// A card as wide as the window.
pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    tokens::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// One row: the label right-aligned in its column, then the control. An empty label keeps the
/// control in line with the rows above.
pub fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(vec2(LABEL_W, ROW_H), layout, |ui| {
            ui.set_min_width(LABEL_W);
            if !label.is_empty() {
                ui.label(RichText::new(format!("{label}:")).color(tokens::TEXT_2));
            }
        });
        add(ui);
    });
}

/// Sets `value` to one of a few choices drawn as one segmented control.
pub fn segmented<T: PartialEq + Clone>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)]) {
    egui::Frame::new()
        .fill(tokens::WELL)
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.spacing_mut().button_padding = vec2(12.0, 3.0);
            for (choice, label) in choices {
                ui.selectable_value(value, choice.clone(), *label);
            }
        });
}

/// `segmented` over plain numbers, each named by `name`.
pub fn segmented_numbers<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[T],
    name: impl Fn(T) -> String,
) {
    let names: Vec<_> = choices.iter().map(|&c| (c, name(c))).collect();
    let choices: Vec<_> = names.iter().map(|(c, n)| (*c, n.as_str())).collect();
    segmented(ui, value, &choices);
}

/// The folder files go to, with a button to choose another and one to go back to `default`.
pub fn folder_row(
    ui: &mut egui::Ui,
    hwnd: HWND,
    label: &str,
    folder: &mut Option<PathBuf>,
    default: &str,
    ask: &str,
) {
    row(ui, label, |ui| {
        let shown = folder
            .as_ref()
            .map_or_else(|| default.to_string(), |p| p.display().to_string());
        ui.label(RichText::new(shown).monospace().color(tokens::TEXT_2));
        if ui.button("Browse...").clicked() {
            if let Some(dir) = dialogs::pick_folder(hwnd, ask) {
                *folder = Some(dir);
            }
        }
        if folder.is_some() && ui.button("Use default").clicked() {
            *folder = None;
        }
    });
}

/// A square check box: accent with a dark tick when on.
pub fn check(
    ui: &mut egui::Ui,
    on: &mut bool,
    label: impl Into<egui::WidgetText>,
) -> egui::Response {
    let text = label.into();
    let name = text.text().to_owned();
    let galley = text.into_galley(ui, None, ui.available_width(), egui::TextStyle::Body);
    let size = vec2(16.0 + 8.0 + galley.size().x, galley.size().y.max(20.0));
    let (r, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let enabled = ui.is_enabled();
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, *on, &name)
    });
    let b = egui::Rect::from_center_size(pos2(r.left() + 8.0, r.center().y), vec2(16.0, 16.0));
    let (fill, edge) = match (*on, resp.hovered() || resp.has_focus()) {
        (true, _) => (tokens::ACCENT, tokens::ACCENT),
        (false, true) => (tokens::WELL, tokens::ACCENT),
        (false, false) => (tokens::WELL, tokens::MUTED),
    };
    let p = ui.painter();
    p.rect(
        b,
        CornerRadius::same(3),
        fill,
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    if *on {
        let at = |x: f32, y: f32| pos2(b.left() + x, b.top() + y);
        let tick = vec![at(3.5, 8.0), at(6.7, 11.2), at(12.5, 5.0)];
        p.add(Shape::line(tick, Stroke::new(2.0_f32, tokens::ON_ACCENT)));
    }
    if resp.has_focus() {
        let ring = Stroke::new(1.0_f32, tokens::TEXT);
        p.rect_stroke(
            b.expand(2.0),
            CornerRadius::same(5),
            ring,
            StrokeKind::Outside,
        );
    }
    let at = pos2(r.left() + 24.0, r.center().y - galley.size().y / 2.0);
    p.galley(at, galley, tokens::TEXT);
    resp
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs_ui::toolbar;

    fn luminance(c: Color32) -> f32 {
        let l = egui::Rgba::from(c);
        0.2126 * l.r() + 0.7152 * l.g() + 0.0722 * l.b()
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn theme_contrast_settings_text_is_at_least_4_5() {
        use tokens::*;
        // Mica behind the window fill: dark Mica stays under #404040 even on a white desktop.
        let mica = crate::prefs_ui::window_fill_over(Color32::from_gray(0x40));
        for (name, text, under) in [
            ("body on a card", TEXT, RAISED),
            ("label on a card", TEXT_2, RAISED),
            ("hint on a card", MUTED, RAISED),
            ("error on a card", ERROR, RAISED),
            ("choice", TEXT, WELL),
            ("chosen segment", ACCENT, SEGMENT_ON),
            ("tick", ON_ACCENT, ACCENT),
            ("tab on Mica", TEXT_2, mica),
            ("hint on Mica", MUTED, mica),
            ("hovered tab", TEXT_2, toolbar::HOVER),
            ("chosen tab", ACCENT, toolbar::PLATE),
        ] {
            let ratio = contrast(text, under);
            assert!(ratio >= 4.5, "{name}: {ratio:.2}");
        }
    }
}
