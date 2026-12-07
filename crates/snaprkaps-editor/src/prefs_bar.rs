//! Settings card for how the capture Mode Bar looks and behaves (`[bar]`).

use snaprkaps_settings::{BarOptions, BAR_APP_CHOICES};

use crate::fields;
use crate::tokens;

pub fn bar_card(ui: &mut egui::Ui, bar: &mut BarOptions, thai: bool) {
    let t = |th: &'static str, en: &'static str| if thai { th } else { en };
    tokens::card_frame().show(ui, |ui| {
        ui.strong(t("แถบจับภาพ", "Capture bar"));
        ui.add_space(4.0);
        fields::drawn(ui, "bar.hint");
        ui.checkbox(
            &mut bar.hint,
            t("แสดงคำแนะนำสั้น ๆ ใต้แถบ", "Show a short hint with the bar"),
        );
        fields::drawn(ui, "bar.dim_idle");
        ui.checkbox(
            &mut bar.dim_idle,
            t("จางลงจนกว่าจะชี้", "Fade until the pointer is on it"),
        );
        fields::drawn(ui, "bar.merge_monitors");
        ui.checkbox(
            &mut bar.merge_monitors,
            t("รวมปุ่มจอเป็นปุ่มเดียว", "One button for all screens"),
        );
        fields::drawn(ui, "bar.animation");
        ui.checkbox(
            &mut bar.animation,
            t("ภาพเคลื่อนไหวเล็ก ๆ", "Small animations"),
        );
        ui.horizontal(|ui| {
            ui.label(t("จำนวนแอปบนแถบ:", "Apps on the bar:"));
            fields::drawn(ui, "bar.max_apps");
            for n in BAR_APP_CHOICES {
                let label = if n == 0 {
                    t("ไม่แสดง", "None").to_string()
                } else {
                    n.to_string()
                };
                ui.radio_value(&mut bar.max_apps, n, label);
            }
        });
        ui.horizontal(|ui| {
            ui.label(t("ตำแหน่งแถบ:", "Bar position:"));
            fields::drawn(ui, "bar.position");
            ui.radio_value(&mut bar.bottom, false, t("บน", "Top"));
            ui.radio_value(&mut bar.bottom, true, t("ล่าง", "Bottom"));
        });
    });
}
