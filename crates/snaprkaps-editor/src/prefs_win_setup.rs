//! The Setup page of the preferences window: draws it and finishes it.

use super::PrefsView;
use crate::prefs_bridge::{commit_setup, SetupSave};
use crate::{prefs_conflict, setup_ui};

impl PrefsView {
    pub(super) fn draw_setup(&mut self, ui: &mut egui::Ui) -> bool {
        let overwrite = prefs_conflict::resolve(
            ui,
            &mut self.setup.conflict,
            &mut self.settings,
            &mut self.fingerprint,
            &mut self.km,
            &self.host,
            self.thai,
        );
        let finish = setup_ui::show(
            ui,
            self.hwnd,
            &mut self.settings,
            &mut self.setup,
            &mut self.km,
            &self.host,
            self.thai,
        );
        if !finish && !overwrite {
            return false;
        }
        match commit_setup(
            &self.host,
            &mut self.settings,
            &mut self.fingerprint,
            self.setup.start_with_windows,
            &self.setup.startup_state,
            overwrite,
            self.thai,
        ) {
            Ok(SetupSave::Done) => {
                self.setup.finished = true;
                true
            }
            Ok(SetupSave::Conflict(conflict)) => {
                self.setup.conflict = Some(conflict);
                false
            }
            Err(e) => {
                self.setup.error = Some(e);
                false
            }
        }
    }
}
