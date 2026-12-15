//! The pieces every Settings section is built from: plain headings with a muted line under
//! them, and "Label:" rows with the label right-aligned in one column (SNAPR-016 board).

use std::path::PathBuf;

use egui::{vec2, RichText, TextStyle, TextWrapMode, WidgetText};
use windows::Win32::Foundation::HWND;

use crate::prefs_ui::fonts::semibold;
use crate::{dialogs, tokens};

#[path = "prefs_controls.rs"]
pub mod controls;
use controls::icons::{self, Icon};
pub use controls::{check, pop_up, segmented, segmented_numbers, slide, switch};

/// Width of the label column (tokens: settings.label_column_px), and of the one on Record,
/// where the live picture stands beside it.
const LABEL_W: f32 = 200.0;
pub const LABEL_W_WIDE: f32 = 414.0;
const ROW_H: f32 = 28.0;

/// One group of settings. On the Settings body it is plain, set apart by its heading; on
/// other backgrounds (Setup) it stands on a card.
pub fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    if ui.visuals().panel_fill == tokens::RAISED {
        ui.scope(add);
        return;
    }
    tokens::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
}

/// A group's heading.
pub fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(semibold(ui, text, 15.0).color(tokens::TEXT));
}

/// A heading with one muted line that says what the group is about.
pub fn heading_with_help(ui: &mut egui::Ui, text: &str, help: &str) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        heading(ui, text);
        ui.label(RichText::new(help).size(13.0).color(tokens::MUTED));
    });
}

/// One row: the label right-aligned in its column, then the control. An empty label keeps the
/// control in line with the rows above.
pub fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    row_at(ui, LABEL_W, label, add);
}

/// `row` with the label column `width` wide.
pub fn row_at(ui: &mut egui::Ui, width: f32, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_H);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(vec2(width, ROW_H), layout, |ui| {
            ui.set_min_width(width);
            if !label.is_empty() {
                ui.label(RichText::new(format!("{label}:")).color(tokens::TEXT));
            }
        });
        add(ui);
    });
}

/// The folder files go to, with a button to choose another and one to go back to `default`.
pub fn folder_row(
    ui: &mut egui::Ui,
    hwnd: HWND,
    (width, label): (f32, &str),
    folder: &mut Option<PathBuf>,
    default: &str,
    ask: &str,
) {
    row_at(ui, width, label, |ui| {
        let shown = folder
            .as_ref()
            .map_or_else(|| default.to_string(), |p| p.display().to_string());
        // A long path shortens so the buttons stay in the window; the whole path is a hover away.
        let buttons = if folder.is_some() { 210.0 } else { 100.0 };
        let path = RichText::new(shown.as_str())
            .monospace()
            .color(tokens::TEXT_2);
        let room = (ui.available_width() - buttons).max(60.0);
        let path = WidgetText::from(path);
        let text = path.into_galley(ui, Some(TextWrapMode::Truncate), room, TextStyle::Monospace);
        ui.label(text).on_hover_text(shown);
        if icon_button(ui, Icon::Folder, "Change").clicked() {
            if let Some(dir) = dialogs::pick_folder(hwnd, ask) {
                *folder = Some(dir);
            }
        }
        if folder.is_some() && ui.button("Use default").clicked() {
            *folder = None;
        }
    });
}

/// A button with a small icon before its label.
pub fn icon_button(ui: &mut egui::Ui, icon: Icon, label: &str) -> egui::Response {
    // The spaces leave room for the icon, which is painted over the finished button.
    let resp = ui.button(format!("      {label}"));
    let at = egui::pos2(resp.rect.left() + 19.0, resp.rect.center().y);
    let at = egui::Rect::from_center_size(at, vec2(14.0, 14.0));
    icons::draw(ui.painter(), at, icon, false, tokens::TEXT);
    resp
}

/// The label column of the tabs without a picture beside it.
pub const fn column(label: &str) -> (f32, &str) {
    (LABEL_W, label)
}

#[cfg(test)]
mod tests {
    use super::controls::SEGMENT_ON;
    use super::*;
    use crate::prefs_ui::toolbar;
    use egui::Color32;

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
        // Dark Mica keeps the brightness of #202020 under any wallpaper; #2A leaves room. The
        // veil and the chosen tab's plate (8% and 9% white) lie on it.
        let lift = |under: f32, by: f32| under + (255.0 - under) * by;
        let glass = lift(42.0, 0.08);
        let plate = Color32::from_gray(lift(glass, 0.09) as u8);
        let glass = Color32::from_gray(glass as u8);
        for (name, text, under) in [
            ("body", TEXT, RAISED),
            ("path", TEXT_2, RAISED),
            ("hint", MUTED, RAISED),
            ("error", ERROR, RAISED),
            ("choice", TEXT_2, WELL),
            ("chosen segment", TEXT, SEGMENT_ON),
            ("pop-up and button", TEXT, CONTROL),
            ("Record on the picture's bar", ON_ACCENT, ACCENT),
            ("title on the glass", TEXT, glass),
            ("tab on the glass", TEXT_2, glass),
            ("chosen tab on the glass", ACCENT, plate),
            ("hovered tab", TEXT_2, toolbar::HOVER),
            ("chosen tab", ACCENT, toolbar::PLATE),
        ] {
            let ratio = contrast(text, under);
            assert!(ratio >= 4.5, "{name}: {ratio:.2}");
        }
    }
}
