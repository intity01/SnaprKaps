//! Settings > Capture and Settings > General.

use egui::RichText;
use snaprkaps_settings::{can_toggle, is_checked, status_text, Settings};
use windows::Win32::Foundation::HWND;

use crate::fields;
use crate::prefs_bar::bar_card;
use crate::prefs_bridge::PrefsHost;
use crate::prefs_pins::{in_bar_order, pinned_apps_card};
use crate::prefs_ui::rows::{check, folder_controls, heading, line, LINE_LABEL_W};
use crate::prefs_ui::{SettingsState, SettingsTab};
use crate::tokens;

const SECTION_GAP: f32 = 14.0;

/// Where auto-save and the screenshots folder are; the Library sends its users there.
pub const FOLDER_TAB: SettingsTab = SettingsTab::General;

/// Capture: the bar beside its picture, then the pinned apps.
pub fn show_capture_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
    host: &PrefsHost,
) {
    let on_bar = in_bar_order(&settings.pinned_apps, &st.apps);
    let on_bar: Vec<_> = on_bar.into_iter().map(|(_, app)| app).collect();
    bar_card(ui, &mut settings.bar, &on_bar);
    ui.add_space(SECTION_GAP);
    pinned_apps_card(ui, hwnd, settings, &mut st.apps, host);
}

/// What an unset auto-save folder means.
pub fn default_folder(thai: bool) -> &'static str {
    if thai {
        "Pictures\\SnaprKaps (ค่าเริ่มต้น)"
    } else {
        "Pictures\\SnaprKaps"
    }
}

/// General: what Windows does for SnaprKaps, then where screenshots are saved.
pub fn show_general_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
    host: &PrefsHost,
) {
    ui.spacing_mut().item_spacing.y = 0.0;
    heading(ui, "Windows");
    ui.add_space(2.0);
    line(ui, "Startup", |ui| startup(ui, st, host));
    let status = status_text(&st.startup_state, false);
    if !status.is_empty() {
        line(ui, "", |ui| drop(ui.label(muted(&status))));
    }
    line(ui, "Capture", |ui| yellow_border(ui, st, host));
    ui.add_space(SECTION_GAP + 8.0);

    heading(ui, "Screenshots");
    ui.add_space(2.0);
    line(ui, "Auto-save", |ui| {
        fields::drawn(ui, "autosave");
        let label = "Save every screenshot to the folder";
        check(ui, &mut settings.autosave, label);
    });
    line(ui, "Folder", |ui| {
        fields::drawn(ui, "autosave_folder");
        folder_controls(
            ui,
            hwnd,
            &mut settings.autosave_folder,
            default_folder(false),
            "Choose the screenshots folder",
        );
    });
    let clips = "Clips have their own folder, on the Record tab.";
    ui.horizontal(|ui| {
        ui.add_space(LINE_LABEL_W + 10.0);
        ui.label(muted(clips));
    });
}

fn muted(text: &str) -> RichText {
    RichText::new(text).size(13.0).color(tokens::MUTED)
}

fn startup(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost) {
    let mut on = is_checked(&st.startup_state);
    let switch = |ui: &mut egui::Ui| check(ui, &mut on, "Start with Windows").changed();
    let can = can_toggle(&st.startup_state);
    if ui.add_enabled_ui(can, switch).inner {
        st.startup_desired = on;
        match (host.set_startup)(on) {
            Ok(state) => st.startup_state = state,
            Err(e) => st.status = Some(Err(e)),
        }
    }
    let right = egui::Layout::right_to_left(egui::Align::Center);
    ui.with_layout(right, |ui| {
        if ui.button("Open Windows startup apps").clicked() {
            (host.open_windows_startup)();
        }
    });
}

/// Windows decides this one and can only be asked, so it is a button and not a switch.
fn yellow_border(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost) {
    let why = "Windows draws a yellow border around a window while it is captured. \
               Windows 11 lets you turn it off.";
    let ask = ui.button("Hide the yellow border Windows adds");
    if ask.on_hover_text(why).clicked() {
        let done = "Windows will leave the border out".to_owned();
        st.borderless_status = Some((host.request_borderless)().map(|()| done));
    }
    match &st.borderless_status {
        Some(Ok(text)) => drop(ui.colored_label(tokens::OK, text)),
        Some(Err(text)) => drop(ui.colored_label(tokens::WARN, text)),
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_opens_folder_tab_where_the_folder_is() {
        let host = fields::tests::host();
        let (mut settings, mut st) = (Settings::default(), SettingsState::new(&host));
        let mut keys = crate::prefs_keys::KeyManagerState::default();
        st.tab = FOLDER_TAB;
        let drawn = fields::tests::drawn_by(|ui| {
            let window = HWND::default();
            crate::prefs_ui::draw_tab(ui, window, &mut settings, &mut st, &mut keys, &host);
        });
        assert!(drawn.contains(&"autosave") && drawn.contains(&"autosave_folder"));
    }

    #[test]
    fn leaving_shortcuts_stops_listening_for_a_key() {
        let host = fields::tests::host();
        let (mut settings, mut st) = (Settings::default(), SettingsState::new(&host));
        let mut keys = crate::prefs_keys::KeyManagerState::default();
        let mut draw = |tab, keys: &mut _| {
            st.tab = tab;
            fields::tests::drawn_by(|ui| {
                let window = HWND::default();
                crate::prefs_ui::show(ui, window, &mut settings, &mut None, &mut st, keys, &host);
            });
        };
        let slot = crate::prefs_slots::KeySlot::Hotkey;
        keys.toggle_recording(slot, &host);
        draw(SettingsTab::Shortcuts, &mut keys);
        assert_eq!(keys.recording, Some(slot));
        draw(SettingsTab::General, &mut keys);
        assert_eq!(keys.recording, None);
    }
}
