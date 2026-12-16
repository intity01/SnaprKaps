//! Settings > Shortcuts: the five keys that work anywhere, the Print Screen switch, then two
//! folds with the keys of the capture bar and of the editor.

use egui::{vec2, Align, Layout, RichText};
use snaprkaps_settings::{field_label, validate_all, KeyScope, Settings, ShortcutIssue};

use crate::fields;
use crate::prefs_bridge::PrefsHost;
use crate::prefs_key_state::{all_default, KeyManagerState};
use crate::prefs_keycaps::{fold_header, key_button, separator};
use crate::prefs_keys::{concerns, messages};
use crate::prefs_slots::{
    clear_slot, default_slot, get_slot, set_slot, KeySlot, BAR_ROWS, EDITOR_ROWS, GLOBAL_ROWS,
};
use crate::prefs_ui::rows::controls::{icon_only, icons::Icon};
use crate::prefs_ui::rows::{check, heading_with};
use crate::{prefs_windows_keys, tokens};

const ROW_H: f32 = 41.0;
/// Room at the right of a row for Try and Reset.
const BUTTONS_W: f32 = 124.0;
const COLUMNS: usize = 3;
const COLUMN_GAP: f32 = 26.0;

struct Keys<'a> {
    settings: &'a mut Settings,
    km: &'a mut KeyManagerState,
    host: &'a PrefsHost,
    issues: Vec<ShortcutIssue>,
}

/// Draws the tab; `true` means the user wants to see Start with Windows, on General.
pub fn show_shortcuts_tab(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    starts_with_windows: bool,
) -> bool {
    km.poll(host);
    let issues = validate_all(settings);
    let mut keys = Keys {
        settings,
        km,
        host,
        issues,
    };
    ui.spacing_mut().item_spacing.y = 0.0;
    keys.head(ui);
    for &slot in GLOBAL_ROWS {
        keys.global_row(ui, slot);
    }
    let replace = &mut keys.settings.replace_windows_keys;
    let to_general = print_screen(ui, replace, starts_with_windows);
    let (bar, editor) = (KeyScope::CaptureBar, KeyScope::Editor);
    keys.fold(ui, bar, "While the capture bar is open", BAR_ROWS);
    keys.fold(ui, editor, "In the editor", EDITOR_ROWS);
    to_general
}

fn print_screen(ui: &mut egui::Ui, replace: &mut bool, starts_with_windows: bool) -> bool {
    let mut to_general = false;
    ui.add_space(12.0);
    fields::drawn(ui, "replace_windows_keys");
    check(ui, replace, "Print Screen also opens the capture bar");
    ui.horizontal(|ui| {
        ui.add_space(50.0);
        let muted = |text: &str| RichText::new(text).size(13.0).color(tokens::MUTED);
        if *replace && !starts_with_windows {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(muted("To keep this after a restart, turn on"));
            let link = ui.link(RichText::new("Start with Windows").size(13.0));
            to_general = link.clicked();
        } else {
            let text = "So does Win+Shift+S. Quit SnaprKaps and the keys are Windows' again.";
            ui.label(muted(text));
        }
    })
    .response
    .on_hover_text(prefs_windows_keys::explanation(false).join("\n\n"));
    ui.add_space(10.0);
    separator(ui);
    to_general
}

impl Keys<'_> {
    fn head(&mut self, ui: &mut egui::Ui) {
        heading_with(ui, "Anywhere in Windows", |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            // Undo sits beside Reset, not in its place, so a double click does not undo.
            let can_undo = self.km.can_undo_reset(self.settings);
            let reset = egui::Button::new("Reset all").min_size(vec2(0.0, 30.0));
            if ui.add_enabled(!all_default(self.settings), reset).clicked() {
                self.km.reset_all(self.settings, self.host);
            }
            let undo = egui::Button::new("Undo reset").min_size(vec2(0.0, 30.0));
            if can_undo && ui.add(undo).clicked() {
                self.km.undo_reset(self.settings, self.host);
            }
        });
        let how = RichText::new("Click a shortcut, then press the new keys.");
        ui.label(how.size(13.0).color(tokens::MUTED));
        ui.add_space(3.0);
    }

    /// The caps of `slot`, with "None" beside them while a key that may stay empty is recorded.
    fn caps(&mut self, ui: &mut egui::Ui, slot: KeySlot) {
        let key = get_slot(self.settings, slot);
        let recording = self.km.recording == Some(slot);
        let name = field_label(slot.field(), false);
        if key_button(ui, name, key, recording).clicked() {
            self.km.toggle_recording(slot, self.host);
        }
        if recording && slot.is_optional() && ui.button("None").clicked() {
            clear_slot(self.settings, slot);
            self.km.toggle_recording(slot, self.host);
            self.km.refresh_probes(self.settings, self.host);
        }
    }

    fn reset(&mut self, slot: KeySlot) {
        if let Some(key) = default_slot(slot) {
            set_slot(self.settings, slot, key);
        } else {
            clear_slot(self.settings, slot);
        }
        self.km.refresh_probes(self.settings, self.host);
    }

    fn changed(&self, slot: KeySlot) -> bool {
        get_slot(self.settings, slot) != default_slot(slot)
    }

    fn global_row(&mut self, ui: &mut egui::Ui, slot: KeySlot) {
        fields::drawn(ui, slot.field());
        let size = vec2(ui.available_width(), ROW_H);
        let left = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(size, left, |ui| {
            ui.set_min_height(ROW_H);
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(field_label(slot.field(), false));
            let right = Layout::right_to_left(Align::Center);
            ui.with_layout(right, |ui| {
                let room = vec2(BUTTONS_W - 12.0, ROW_H);
                ui.allocate_ui_with_layout(room, right, |ui| {
                    ui.set_min_width(room.x);
                    self.row_buttons(ui, slot);
                });
                self.caps(ui, slot);
            });
        });
        self.said(ui, slot, None);
        separator(ui);
    }

    /// Reset at the right end of the row when the key was changed, and Try before it.
    fn row_buttons(&mut self, ui: &mut egui::Ui, slot: KeySlot) {
        let trying = self.km.try_slot == Some(slot);
        if !trying && self.changed(slot) && ui.button("Reset").clicked() {
            self.reset(slot);
        }
        if self.km.try_heard_at.is_some_and(|(s, _)| s == slot) {
            ui.colored_label(tokens::OK, "Heard");
        } else if let Some(key) = get_slot(self.settings, slot) {
            let (text, color) = if trying {
                ("Press it now", tokens::ACCENT)
            } else {
                ("Try", tokens::MUTED)
            };
            let text = RichText::new(text).color(color);
            let button = ui.add(egui::Button::new(text).frame(false));
            let what = "Press the shortcut to check that Windows passes it to SnaprKaps";
            if button.on_hover_text(what).clicked() {
                self.km.toggle_try(slot, key, self.host);
            }
        }
    }

    /// What is wrong with the key of `slot`, under it; `name` says which key it is about.
    fn said(&self, ui: &mut egui::Ui, slot: KeySlot, name: Option<&str>) {
        let key = get_slot(self.settings, slot);
        let refused = self.km.record_error.as_ref();
        let refused = refused.filter(|_| self.km.recording == Some(slot));
        let refused = refused.map(|text| (tokens::ERROR, text.clone()));
        let all = messages(slot, key, self.km, &self.issues, false);
        for (color, text) in refused.into_iter().chain(all) {
            let text = name.map_or(text.clone(), |name| format!("{name}: {text}"));
            ui.colored_label(color, RichText::new(text).size(13.0));
            ui.add_space(6.0);
        }
    }

    fn fold(&mut self, ui: &mut egui::Ui, scope: KeyScope, title: &str, rows: &[KeySlot]) {
        let wrong = |slot: &&KeySlot| self.issues.iter().any(|i| concerns(i, **slot));
        let to_fix = rows.iter().filter(wrong).count();
        let open = self.km.open == Some(scope);
        if fold_header(ui, title, rows.len(), to_fix, open).clicked() {
            self.km.toggle_fold(scope);
        }
        separator(ui);
        if !open {
            return;
        }
        ui.add_space(8.0);
        let gaps = COLUMN_GAP * (COLUMNS as f32 - 1.0);
        let cell = vec2((ui.available_width() - gaps) / COLUMNS as f32, 36.0);
        for group in rows.chunks(COLUMNS) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = COLUMN_GAP;
                for &slot in group {
                    let left = Layout::left_to_right(Align::Center);
                    ui.allocate_ui_with_layout(cell, left, |ui| {
                        ui.set_min_size(cell);
                        self.small_row(ui, slot);
                    });
                }
            });
            for &slot in group {
                self.said(ui, slot, Some(field_label(slot.field(), false)));
            }
        }
        ui.add_space(8.0);
    }

    fn small_row(&mut self, ui: &mut egui::Ui, slot: KeySlot) {
        fields::drawn(ui, slot.field());
        ui.spacing_mut().item_spacing.x = 2.0;
        let name = field_label(slot.field(), false);
        ui.label(RichText::new(name).size(13.5).color(tokens::TEXT_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if self.changed(slot) && self.km.recording != Some(slot) {
                let what = format!("Reset {name}");
                if icon_only(ui, Icon::Refresh, &what, true).clicked() {
                    self.reset(slot);
                }
            }
            self.caps(ui, slot);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every text on the tab, drawn once with `open` unfolded.
    fn texts(settings: &mut Settings, open: Option<KeyScope>) -> String {
        let mut km = KeyManagerState {
            open,
            ..Default::default()
        };
        let host = fields::tests::host();
        let ctx = egui::Context::default();
        let out = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                show_shortcuts_tab(ui, settings, &mut km, &host, true);
            });
        });
        let text = |shape: &egui::epaint::ClippedShape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        };
        let all: Vec<_> = out.shapes.iter().filter_map(text).collect();
        all.join("\n")
    }

    #[test]
    fn fold_shows_conflict_while_closed_and_names_it_when_open() {
        let mut settings = Settings::default();
        assert!(!texts(&mut settings, None).contains("to fix"));
        settings.bar_keys.window = settings.bar_keys.region;
        let closed = texts(&mut settings, None);
        assert!(closed.contains("2 to fix") && !closed.contains("Duplicates"));
        // The other fold has nothing to fix, also when it is the open one.
        let other = texts(&mut settings, Some(KeyScope::Editor));
        assert_eq!(other.matches("to fix").count(), 1);
        let open = texts(&mut settings, Some(KeyScope::CaptureBar));
        for (key, other) in [("Region", "Window"), ("Window", "Region")] {
            let said = format!("{key}: Duplicates Capture bar: {other}");
            assert!(open.contains(&said), "{said} not in {open}");
        }
    }
}
