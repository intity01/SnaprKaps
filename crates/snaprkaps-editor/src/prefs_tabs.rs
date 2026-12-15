//! Individual Settings tabs backed by shared widgets in `prefs_widgets.rs`.

use egui::RichText;
use snaprkaps_settings::{
    can_toggle, is_checked, needs_system_settings_link, status_text, Settings,
};
use windows::Win32::Foundation::HWND;

use crate::dialogs;
use crate::fields;
use crate::prefs_bar::bar_card;
use crate::prefs_bridge::PrefsHost;
use crate::prefs_pins::pinned_apps_card;
use crate::prefs_ui::record::row;
use crate::prefs_ui::{see_also, SettingsState, SettingsTab};
use crate::prefs_widgets::{borderless_card, frame_card};
use crate::tokens;

/// Capture: the bar, pinned apps, the yellow border and the default frame.
pub fn show_capture_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
    host: &PrefsHost,
) {
    bar_card(ui, &mut settings.bar, false);
    ui.add_space(8.0);
    pinned_apps_card(ui, hwnd, settings, &mut st.apps, &*host.open_apps, false);
    ui.add_space(8.0);
    borderless_card(
        ui,
        &mut st.borderless_status,
        &*host.request_borderless,
        false,
    );
    ui.add_space(8.0);
    frame_card(ui, Some(hwnd), &mut settings.frame, true, false);
}

/// Files: auto-saved screenshots and the editor's line width and colours.
pub fn show_files_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
) {
    tokens::card_frame().show(ui, |ui| {
        ui.strong("Screenshots");
        fields::drawn(ui, "autosave");
        ui.checkbox(&mut settings.autosave, "Auto-save every screenshot");
        fields::drawn(ui, "autosave_folder");
        row(ui, "Screenshots folder", |ui| {
            let folder = settings
                .autosave_folder
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| default_folder(false).into());
            ui.label(RichText::new(folder).monospace().color(tokens::TEXT_2));
            if ui.button("Browse...").clicked() {
                if let Some(dir) = dialogs::pick_folder(hwnd, "Choose the screenshots folder") {
                    settings.autosave_folder = Some(dir);
                }
            }
        });
        see_also(
            ui,
            st,
            "Clips have their own folder: see Record",
            SettingsTab::Record,
        );
    });
    ui.add_space(8.0);
    tokens::card_frame().show(ui, |ui| {
        ui.strong("Editor");
        fields::drawn(ui, "width");
        row(ui, "Line width", |ui| {
            ui.add(egui::Slider::new(
                &mut settings.width,
                snaprkaps_settings::WIDTH_RANGE,
            ));
        });
        fields::drawn(ui, "palette");
        row(ui, "Colours", |ui| {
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
        "Pictures\\SnaprKaps (default)"
    }
}

pub fn show_general_tab(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost, thai: bool) {
    tokens::card_frame().show(ui, |ui| {
        let mut checked = is_checked(&st.startup_state);
        let lbl = if thai {
            "เปิด SnaprKaps เมื่อเริ่ม Windows"
        } else {
            "Start SnaprKaps with Windows"
        };
        ui.add_enabled_ui(can_toggle(&st.startup_state), |ui| {
            if ui.checkbox(&mut checked, lbl).changed() {
                st.startup_desired = checked;
                match (host.set_startup)(checked) {
                    Ok(new_state) => st.startup_state = new_state,
                    Err(e) => st.status = Some(Err(e)),
                }
            }
        });
        ui.label(RichText::new(status_text(&st.startup_state, thai)).color(tokens::MUTED));
        if needs_system_settings_link(&st.startup_state) {
            let link = if thai {
                "เปิดหน้า Startup ของ Windows"
            } else {
                "Open Windows Startup Settings"
            };
            if ui.link(link).clicked() {
                (host.open_windows_startup)();
            }
        }
    });
}
