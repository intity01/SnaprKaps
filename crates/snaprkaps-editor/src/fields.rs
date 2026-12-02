//! Which settings the window draws a control for. Each control reports its key where it is
//! added, and a test draws every tab and compares the keys with the file's schema.

/// Called next to the control that edits `key`. Only tests keep the record.
pub fn drawn(ui: &egui::Ui, key: &'static str) {
    #[cfg(test)]
    ui.ctx().data_mut(|d| {
        d.get_temp_mut_or_default::<tests::Drawn>(egui::Id::NULL)
            .0
            .insert(key);
    });
    #[cfg(not(test))]
    let _ = (ui, key);
}

#[cfg(test)]
pub mod tests {
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use snaprkaps_settings::{Settings, StartupState, SCHEMA_KEYS};
    use windows::Win32::Foundation::HWND;

    use crate::prefs_bridge::PrefsHost;
    use crate::prefs_keys::{show_shortcuts_tab, KeyManagerState};
    use crate::prefs_slots::KeySlot;
    use crate::prefs_tabs::{show_autosave_editor_tab, show_capture_bar_tab, show_frame_tab};
    use crate::prefs_ui::SettingsState;

    #[derive(Clone, Default)]
    pub struct Drawn(pub BTreeSet<&'static str>);

    fn host() -> PrefsHost {
        PrefsHost {
            settings_path: None,
            settings: Settings::default(),
            fingerprint: None,
            startup_state: StartupState::Disabled,
            version: "test",
            git_hash: "test",
            is_store: false,
            updater_present: false,
            open_apps: Arc::new(Vec::new),
            probe_hotkey: Arc::new(|_| Some(true)),
            arm_try: Arc::new(|_| {}),
            take_try_heard: Arc::new(|| false),
            apply_settings: Arc::new(|_, _, _| Err("not in this test".into())),
            refresh_startup: Arc::new(|| StartupState::Disabled),
            set_startup: Arc::new(|_| Ok(StartupState::Disabled)),
            open_windows_startup: Arc::new(|| {}),
            open_settings_folder: Arc::new(|| {}),
            open_url: Arc::new(|_| {}),
            launch_updater: Arc::new(|| Ok(())),
            request_borderless: Arc::new(|| Ok(())),
        }
    }

    #[test]
    fn a_try_that_hears_its_key_is_released() {
        let released = Arc::new(AtomicBool::new(false));
        let seen = Arc::clone(&released);
        let mut host = host();
        host.take_try_heard = Arc::new(|| true);
        host.arm_try = Arc::new(move |key| seen.store(key.is_none(), Ordering::SeqCst));
        let mut keys = KeyManagerState {
            try_slot: Some(KeySlot::Hotkey),
            ..Default::default()
        };
        keys.poll(&host);
        assert!(keys.try_slot.is_none() && released.load(Ordering::SeqCst));
    }

    #[test]
    fn every_schema_key_has_a_control_on_some_tab() {
        let host = host();
        let mut settings = Settings::default();
        let mut state = SettingsState::new(&host);
        let mut keys = KeyManagerState::default();
        let ctx = egui::Context::default();
        let owner = HWND::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                show_shortcuts_tab(ui, &mut settings, &mut keys, &host, false);
                let replace = &mut settings.replace_windows_keys;
                crate::prefs_windows_keys::card(ui, replace, false, false);
                show_capture_bar_tab(ui, owner, &mut settings, &mut state, &host, false);
                show_frame_tab(ui, owner, &mut settings, false);
                show_autosave_editor_tab(ui, owner, &mut settings, false);
            });
        });
        let drawn = ctx.data_mut(|d| d.get_temp_mut_or_default::<Drawn>(egui::Id::NULL).clone());
        let schema: BTreeSet<&str> = SCHEMA_KEYS.iter().copied().collect();
        assert_eq!(drawn.0, schema, "controls drawn and settings keys differ");
    }
}
