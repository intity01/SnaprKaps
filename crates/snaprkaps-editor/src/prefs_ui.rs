//! 6-tab Settings window with live validation and the external-change guard.

use snaprkaps_settings::{
    describe_error, is_checked, validate_for_save, FileFingerprint, Settings, StartupState,
};
use windows::Win32::Foundation::HWND;

use crate::prefs_about::{self, AboutUiState};
use crate::prefs_bridge::{AppCandidate, PrefsHost, PrefsPage};
use crate::prefs_conflict::{self, Conflict};
use crate::prefs_keys::{show_shortcuts_tab, KeyManagerState};
use crate::prefs_tabs::{
    show_autosave_editor_tab, show_capture_bar_tab, show_frame_tab, show_general_tab,
};
use crate::{prefs_windows_keys, tokens};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Shortcuts,
    CaptureBar,
    Frame,
    AutosaveEditor,
    General,
    About,
}

pub struct SettingsState {
    pub tab: SettingsTab,
    pub apps: Vec<AppCandidate>,
    pub startup_state: StartupState,
    pub startup_desired: bool,
    pub conflict: Option<Conflict>,
    pub borderless_status: Option<Result<String, String>>,
    pub status: Option<Result<String, String>>,
    pub switch_to: Option<PrefsPage>,
    pub about: AboutUiState,
}

impl SettingsState {
    pub fn new(host: &PrefsHost) -> Self {
        Self {
            tab: SettingsTab::Shortcuts,
            apps: (host.open_apps)(),
            startup_state: host.startup_state.clone(),
            startup_desired: is_checked(&host.startup_state),
            conflict: None,
            borderless_status: None,
            status: None,
            switch_to: None,
            about: AboutUiState::default(),
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) -> (bool, bool) {
    let mut should_close = false;
    let mut saved_now = false;

    ui.horizontal(|ui| {
        let tabs = if thai {
            [
                (SettingsTab::Shortcuts, "ปุ่มลัด"),
                (SettingsTab::CaptureBar, "แถบจับภาพ"),
                (SettingsTab::Frame, "กรอบภาพ"),
                (SettingsTab::AutosaveEditor, "บันทึก & Editor"),
                (SettingsTab::General, "ทั่วไป & เริ่มระบบ"),
                (SettingsTab::About, "เกี่ยวกับ & อัปเดต"),
            ]
        } else {
            [
                (SettingsTab::Shortcuts, "Shortcuts"),
                (SettingsTab::CaptureBar, "Capture Bar"),
                (SettingsTab::Frame, "Frame"),
                (SettingsTab::AutosaveEditor, "Auto-save & Editor"),
                (SettingsTab::General, "General"),
                (SettingsTab::About, "About"),
            ]
        };
        for (tab, lbl) in tabs {
            ui.selectable_value(&mut st.tab, tab, lbl);
        }
    });
    ui.separator();

    if prefs_conflict::show(ui, settings, fingerprint, st, km, host, thai) {
        should_close = true;
        saved_now = true;
    }

    egui::ScrollArea::vertical()
        .max_height(410.0)
        .show(ui, |ui| match st.tab {
            SettingsTab::Shortcuts => {
                let replace = &mut settings.replace_windows_keys;
                let on = is_checked(&st.startup_state);
                if prefs_windows_keys::card(ui, replace, on, thai) {
                    match (host.set_startup)(true) {
                        Ok(state) => st.startup_state = state,
                        Err(e) => st.status = Some(Err(e)),
                    }
                }
                ui.add_space(8.0);
                show_shortcuts_tab(ui, settings, km, host, thai);
            }
            SettingsTab::CaptureBar => show_capture_bar_tab(ui, hwnd, settings, st, host, thai),
            SettingsTab::Frame => show_frame_tab(ui, hwnd, settings, thai),
            SettingsTab::AutosaveEditor => show_autosave_editor_tab(ui, hwnd, settings, thai),
            SettingsTab::General => show_general_tab(ui, st, host, thai),
            SettingsTab::About => prefs_about::show_about_tab(ui, hwnd, st, host, thai),
        });

    ui.separator();
    ui.horizontal(|ui| {
        if let Some(res) = &st.status {
            match res {
                Ok(msg) => ui.colored_label(tokens::OK, msg),
                Err(err) => ui.colored_label(tokens::ERROR, err),
            };
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let errs = validate_for_save(settings, thai);
            if ui
                .add(tokens::accent_button(if thai {
                    "บันทึก"
                } else {
                    "Save"
                }))
                .clicked()
            {
                if let Some(first) = errs.first() {
                    st.status = Some(Err(describe_error(first, thai)));
                } else if prefs_conflict::save(settings, fingerprint, st, host, false) {
                    saved_now = true;
                    should_close = true;
                }
            }
            if ui.button(if thai { "ยกเลิก" } else { "Cancel" }).clicked() {
                should_close = true;
            }
        });
    });

    (should_close, saved_now)
}
