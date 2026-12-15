//! Individual Settings tabs backed by shared widgets in `prefs_widgets.rs`.

use egui::RichText;
use snaprkaps_settings::{can_toggle, is_checked, status_text, Settings};
use windows::Win32::Foundation::HWND;

use crate::fields;
use crate::prefs_bar::bar_card;
use crate::prefs_bridge::PrefsHost;
use crate::prefs_pins::pinned_apps_card;
use crate::prefs_ui::rows::{
    card, check, column, folder_row, heading, heading_with_help, row, slide,
};
use crate::prefs_ui::SettingsState;
use crate::prefs_widgets::{borderless_card, frame_card};
use crate::tokens;

const SECTION_GAP: f32 = 14.0;

/// Capture: the bar, pinned apps, the yellow border and the default frame.
pub fn show_capture_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
    host: &PrefsHost,
) {
    bar_card(ui, &mut settings.bar);
    ui.add_space(SECTION_GAP);
    pinned_apps_card(ui, hwnd, settings, &mut st.apps, &*host.open_apps, false);
    ui.add_space(SECTION_GAP);
    borderless_card(
        ui,
        &mut st.borderless_status,
        &*host.request_borderless,
        false,
    );
    ui.add_space(SECTION_GAP);
    frame_card(ui, Some(hwnd), &mut settings.frame, true, false);
}

/// Files: auto-saved screenshots and the editor's line width and colours.
pub fn show_files_tab(ui: &mut egui::Ui, hwnd: HWND, settings: &mut Settings) {
    card(ui, |ui| {
        let help = "Clips have their own folder, on the Record tab.";
        heading_with_help(ui, "Screenshots", help);
        fields::drawn(ui, "autosave");
        row(ui, "Auto-save", |ui| {
            check(
                ui,
                &mut settings.autosave,
                "Save every screenshot to the folder",
            );
        });
        fields::drawn(ui, "autosave_folder");
        folder_row(
            ui,
            hwnd,
            column("Screenshots folder"),
            &mut settings.autosave_folder,
            default_folder(false),
            "Choose the screenshots folder",
        );
    });
    ui.add_space(SECTION_GAP);
    card(ui, |ui| {
        heading(ui, "Editor");
        fields::drawn(ui, "width");
        row(ui, "Line width", |ui| {
            let range = snaprkaps_settings::WIDTH_RANGE;
            slide(ui, egui::Slider::new(&mut settings.width, range));
        });
        fields::drawn(ui, "palette");
        row(ui, "Colours", |ui| {
            ui.spacing_mut().interact_size.x = 28.0; // the swatches' width
            for rgba in &mut settings.palette {
                let mut c =
                    egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
                if ui.color_edit_button_srgba(&mut c).changed() {
                    *rgba = [c.r(), c.g(), c.b(), c.a()];
                }
            }
            if ui.button("Reset colours").clicked() {
                settings.palette = Settings::default().palette;
            }
        });
    });
}

/// What an unset auto-save folder means.
pub fn default_folder(thai: bool) -> &'static str {
    if thai {
        "Pictures\\SnaprKaps (ค่าเริ่มต้น)"
    } else {
        "Pictures\\SnaprKaps"
    }
}

pub fn show_general_tab(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost) {
    card(ui, |ui| {
        heading(ui, "Startup");
        row(ui, "At sign-in", |ui| {
            let mut checked = is_checked(&st.startup_state);
            ui.add_enabled_ui(can_toggle(&st.startup_state), |ui| {
                if check(ui, &mut checked, "Start SnaprKaps with Windows").changed() {
                    st.startup_desired = checked;
                    match (host.set_startup)(checked) {
                        Ok(new_state) => st.startup_state = new_state,
                        Err(e) => st.status = Some(Err(e)),
                    }
                }
            });
        });
        let status = status_text(&st.startup_state, false);
        if !status.is_empty() {
            row(ui, "", |ui| {
                ui.label(RichText::new(status).color(tokens::MUTED));
            });
        }
        row(ui, "", |ui| {
            if ui.button("Open Windows startup apps").clicked() {
                (host.open_windows_startup)();
            }
        });
    });
}
