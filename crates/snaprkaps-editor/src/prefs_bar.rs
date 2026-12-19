//! Settings > Capture: how the capture bar looks and behaves (`[bar]`), beside a live picture
//! of it.

use snaprkaps_settings::{BarOptions, BAR_APP_CHOICES};

use crate::fields;
use crate::prefs_bridge::AppCandidate;
use crate::prefs_ui::rows::{beside_picture, check, line, segmented, segmented_numbers};

#[path = "prefs_bar_preview.rs"]
mod preview;

/// `apps` are the ones the bar would show, in its order.
pub fn bar_card(ui: &mut egui::Ui, bar: &mut BarOptions, apps: &[&AppCandidate]) {
    let now = *bar;
    beside_picture(
        ui,
        |ui| preview::show(ui, &now, apps),
        |ui| {
            line(ui, "Position", |ui| {
                fields::drawn(ui, "bar.position");
                segmented(ui, &mut bar.bottom, &[(false, "Top"), (true, "Bottom")]);
            });
            line(ui, "Apps", |ui| {
                fields::drawn(ui, "bar.max_apps");
                segmented_numbers(ui, &mut bar.max_apps, &BAR_APP_CHOICES, |n| match n {
                    0 => "None".to_string(),
                    n => n.to_string(),
                });
            });
            line(ui, "Show", |ui| {
                fields::drawn(ui, "bar.hint");
                check(ui, &mut bar.hint, "Hints beside the bar");
            });
            line(ui, "", |ui| {
                fields::drawn(ui, "bar.merge_monitors");
                check(ui, &mut bar.merge_monitors, "One button for all screens");
            });
            line(ui, "", |ui| {
                fields::drawn(ui, "bar.dim_idle");
                check(ui, &mut bar.dim_idle, "Fade when not in use");
            });
            line(ui, "", |ui| {
                fields::drawn(ui, "bar.animation");
                check(ui, &mut bar.animation, "Small animations");
            });
        },
    );
}
