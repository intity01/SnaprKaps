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
pub use controls::{check, icon_only, pop_up, segmented, segmented_numbers, slide, switch};

/// Width of the label column on Record, where the live picture stands beside it.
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

/// A group's heading with its buttons at the right edge; the first one added is the outermost.
pub fn heading_with(ui: &mut egui::Ui, text: &str, buttons: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(30.0);
        heading(ui, text);
        let right = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(right, buttons);
    });
}

/// Width of the live picture on Capture and Editor (SNAPR-018 mock-up).
pub const PICTURE_W: f32 = 280.0;

/// A live picture at the left with the settings it shows beside it.
pub fn beside_picture(
    ui: &mut egui::Ui,
    picture: impl FnOnce(&mut egui::Ui),
    settings: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        picture(ui);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            settings(ui);
        });
    });
}

/// Width of the label column of `line`.
pub const LINE_LABEL_W: f32 = 118.0;
const LINE_H: f32 = 30.0;
const LINE_GAP: f32 = 4.0;

/// One row of the SNAPR-018 tabs: a narrower label column and no colon. 38 high in all, so
/// rows stand directly under each other.
pub fn line(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(LINE_GAP);
    ui.horizontal(|ui| {
        ui.set_min_height(LINE_H);
        ui.spacing_mut().item_spacing.x = 10.0;
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(vec2(LINE_LABEL_W, LINE_H), layout, |ui| {
            ui.set_min_width(LINE_LABEL_W);
            if !label.is_empty() {
                ui.label(RichText::new(label).color(tokens::TEXT));
            }
        });
        add(ui);
    });
    ui.add_space(LINE_GAP);
}

/// One row of Record: the label right-aligned in a column `width` wide, then the control. An
/// empty label keeps the control in line with the rows above.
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
pub fn folder_controls(
    ui: &mut egui::Ui,
    hwnd: HWND,
    folder: &mut Option<PathBuf>,
    default: &str,
    ask: &str,
) {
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
