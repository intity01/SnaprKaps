//! The Setup page of the preferences window: draws it and finishes it.

use super::PrefsView;
use crate::prefs_bridge::{commit_setup, SetupSave};
use crate::prefs_ui::{self, titlebar};
use crate::{place, prefs_conflict, setup_ui, tokens};

impl PrefsView {
    /// The title band when the window has its own, then Setup on the solid fill.
    pub(super) fn draw_setup_page(&mut self, ui: &mut egui::Ui) -> bool {
        let mut body = ui.max_rect();
        if self.glass {
            let mut band = body;
            band.max.y = body.top() + titlebar::HEIGHT;
            ui.painter().rect_filled(band, 0.0, titlebar::veil());
            titlebar::draw(ui, body, place::pick("ตั้งค่าเริ่มต้น", "Setup"));
            body.min.y += titlebar::HEIGHT;
        }
        let solid = prefs_ui::window_fill_over(tokens::GROUND);
        ui.painter().rect_filled(body, 0.0, solid);
        let inner = egui::UiBuilder::new().max_rect(body.shrink(16.0));
        ui.scope_builder(inner, |ui| self.draw_setup(ui)).inner
    }

    fn draw_setup(&mut self, ui: &mut egui::Ui) -> bool {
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
