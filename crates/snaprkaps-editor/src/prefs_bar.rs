//! Settings card for how the capture Mode Bar looks and behaves (`[bar]`).

use snaprkaps_settings::{BarOptions, BAR_APP_CHOICES};

use crate::fields;
use crate::prefs_ui::rows::{card, check, row, segmented};

pub fn bar_card(ui: &mut egui::Ui, bar: &mut BarOptions) {
    card(ui, |ui| {
        ui.strong("Capture bar");
        row(ui, "Bar position", |ui| {
            fields::drawn(ui, "bar.position");
            segmented(ui, &mut bar.bottom, &[(false, "Top"), (true, "Bottom")]);
        });
        row(ui, "Apps on the bar", |ui| {
            fields::drawn(ui, "bar.max_apps");
            let names = BAR_APP_CHOICES.map(|n| match n {
                0 => "None".to_string(),
                n => n.to_string(),
            });
            let choices: Vec<_> = BAR_APP_CHOICES
                .into_iter()
                .zip(names.iter().map(String::as_str))
                .collect();
            segmented(ui, &mut bar.max_apps, &choices);
        });
        row(ui, "Show", |ui| {
            fields::drawn(ui, "bar.merge_monitors");
            check(ui, &mut bar.merge_monitors, "One button for all screens");
        });
        row(ui, "", |ui| {
            fields::drawn(ui, "bar.hint");
            check(ui, &mut bar.hint, "Hints under the bar");
        });
        row(ui, "", |ui| {
            fields::drawn(ui, "bar.dim_idle");
            check(ui, &mut bar.dim_idle, "Fade until the pointer is on it");
        });
        row(ui, "", |ui| {
            fields::drawn(ui, "bar.animation");
            check(ui, &mut bar.animation, "Small animations");
        });
    });
}
