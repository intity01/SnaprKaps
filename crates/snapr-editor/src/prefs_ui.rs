//! 6-tab Settings window with live validation, ExternalChange conflict guard, and parity test.

use snapr_settings::{is_checked, validate_for_save, FileFingerprint, Settings, StartupState};
use windows::Win32::Foundation::HWND;

use crate::prefs_bridge::{AppCandidate, PrefsHost, PrefsPage, SaveOutcome};
use crate::prefs_keys::{show_shortcuts_tab, KeyManagerState};
use crate::prefs_tabs::{
    show_about_tab, show_autosave_editor_tab, show_capture_bar_tab, show_frame_tab,
    show_general_tab,
};
use crate::tokens;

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
    pub external_change: bool,
    pub borderless_status: Option<Result<String, String>>,
    pub status: Option<Result<String, String>>,
    pub switch_to: Option<PrefsPage>,
}

impl SettingsState {
    pub fn new(host: &PrefsHost) -> Self {
        Self {
            tab: SettingsTab::Shortcuts,
            apps: (host.open_apps)(),
            startup_state: host.startup_state.clone(),
            startup_desired: is_checked(&host.startup_state),
            external_change: false,
            borderless_status: None,
            status: None,
            switch_to: None,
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
                (SettingsTab::Frame, "กรอบ Recordly"),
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

    if st.external_change {
        let (close_banner, saved_banner) =
            show_external_banner(ui, settings, fingerprint, st, km, host, thai);
        should_close |= close_banner;
        saved_now |= saved_banner;
    }

    egui::ScrollArea::vertical()
        .max_height(410.0)
        .show(ui, |ui| match st.tab {
            SettingsTab::Shortcuts => show_shortcuts_tab(ui, settings, km, host, thai),
            SettingsTab::CaptureBar => show_capture_bar_tab(ui, hwnd, settings, st, host, thai),
            SettingsTab::Frame => show_frame_tab(ui, hwnd, settings, thai),
            SettingsTab::AutosaveEditor => show_autosave_editor_tab(ui, hwnd, settings, thai),
            SettingsTab::General => show_general_tab(ui, st, host, thai),
            SettingsTab::About => show_about_tab(ui, st, host, thai),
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
                if let Some((_, first)) = errs.first() {
                    st.status = Some(Err(first.clone()));
                } else {
                    match (host.apply_settings)(settings.clone(), *fingerprint, false) {
                        Ok(SaveOutcome::Saved {
                            fingerprint: fp,
                            settings: s,
                        }) => {
                            *fingerprint = Some(fp);
                            *settings = *s;
                            saved_now = true;
                            should_close = true;
                        }
                        Ok(SaveOutcome::ExternalChange) => st.external_change = true,
                        Err(e) => st.status = Some(Err(e)),
                    }
                }
            }
            if ui.button(if thai { "ยกเลิก" } else { "Cancel" }).clicked() {
                should_close = true;
            }
        });
    });

    (should_close, saved_now)
}

fn show_external_banner(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) -> (bool, bool) {
    let mut should_close = false;
    let mut saved_now = false;
    tokens::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.colored_label(
                tokens::WARN,
                if thai {
                    "ไฟล์ settings.toml ถูกแก้ไขจากภายนอก"
                } else {
                    "settings.toml changed on disk outside this window."
                },
            );
            if ui
                .button(if thai {
                    "โหลดใหม่จากไฟล์"
                } else {
                    "Reload from disk"
                })
                .clicked()
            {
                if let Some(path) = &host.settings_path {
                    if let Ok(text) = std::fs::read_to_string(path) {
                        let (parsed, _) = snapr_settings::parse(&text);
                        *settings = parsed;
                        *fingerprint = snapr_settings::fingerprint(path).ok().flatten();
                        st.external_change = false;
                        km.refresh_probes(settings, host);
                    }
                }
            }
            if ui
                .button(if thai {
                    "เขียนทับไฟล์"
                } else {
                    "Overwrite anyway"
                })
                .clicked()
            {
                match (host.apply_settings)(settings.clone(), *fingerprint, true) {
                    Ok(SaveOutcome::Saved {
                        fingerprint: fp,
                        settings: s,
                    }) => {
                        *fingerprint = Some(fp);
                        *settings = *s;
                        st.external_change = false;
                        saved_now = true;
                        should_close = true;
                    }
                    Err(e) => st.status = Some(Err(e)),
                    Ok(SaveOutcome::ExternalChange) => {}
                }
            }
        });
    });
    ui.add_space(4.0);
    (should_close, saved_now)
}

#[cfg(test)]
pub const UI_SCHEMA_KEYS: &[&str] = &[
    "hotkey",
    "hotkey_fullscreen",
    "hotkey_repeat",
    "hotkey_last_editor",
    "palette",
    "width",
    "autosave",
    "autosave_folder",
    "pinned_apps",
    "bar_keys.region",
    "bar_keys.window",
    "bar_keys.fullscreen",
    "bar_keys.app_1",
    "bar_keys.app_2",
    "bar_keys.app_3",
    "bar_keys.app_4",
    "bar_keys.app_5",
    "bar_keys.app_6",
    "bar_keys.cancel",
    "bar_keys.hide",
    "bar.hint",
    "bar.dim_idle",
    "bar.merge_monitors",
    "bar.max_apps",
    "bar.position",
    "bar.animation",
    "editor_keys.select",
    "editor_keys.arrow",
    "editor_keys.rect",
    "editor_keys.pen",
    "editor_keys.highlighter",
    "editor_keys.text",
    "editor_keys.step",
    "editor_keys.blur",
    "editor_keys.pixelate",
    "editor_keys.crop",
    "editor_keys.undo",
    "editor_keys.redo",
    "editor_keys.copy",
    "editor_keys.save",
    "editor_keys.zoom_fit",
    "editor_keys.zoom_actual",
    "editor_keys.delete",
    "editor_keys.deselect",
    "frame.enabled",
    "frame.background",
    "frame.padding",
    "frame.corner_radius",
    "frame.shadow",
    "frame.aspect",
    "frame.window_bar",
];

#[cfg(test)]
mod tests {
    use super::UI_SCHEMA_KEYS;
    use snapr_settings::SCHEMA_KEYS;
    use std::collections::BTreeSet;

    #[test]
    fn every_schema_key_has_a_settings_field() {
        let ui: BTreeSet<&str> = UI_SCHEMA_KEYS.iter().copied().collect();
        let schema: BTreeSet<&str> = SCHEMA_KEYS.iter().copied().collect();
        assert_eq!(
            ui, schema,
            "UI_SCHEMA_KEYS and snapr_settings::SCHEMA_KEYS diverged"
        );
    }
}
