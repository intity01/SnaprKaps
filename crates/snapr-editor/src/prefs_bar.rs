//! Settings card for how the capture Mode Bar looks and behaves (`[bar]`).

use snapr_settings::{BarOptions, BAR_APP_CHOICES};

use crate::tokens;

pub fn bar_card(ui: &mut egui::Ui, bar: &mut BarOptions, thai: bool) {
    let t = |th: &'static str, en: &'static str| if thai { th } else { en };
    tokens::card_frame().show(ui, |ui| {
        ui.strong(t("แถบจับภาพ", "Capture bar"));
        ui.add_space(4.0);
        ui.checkbox(
            &mut bar.hint,
            t("แสดงคำแนะนำสั้น ๆ ใต้แถบ", "Show a short hint with the bar"),
        );
        ui.checkbox(
            &mut bar.dim_idle,
            t("จางลงจนกว่าจะชี้", "Fade until the pointer is on it"),
        );
        ui.checkbox(
            &mut bar.merge_monitors,
            t("รวมปุ่มจอเป็นปุ่มเดียว", "One button for all screens"),
        );
        ui.checkbox(
            &mut bar.animation,
            t("ภาพเคลื่อนไหวเล็ก ๆ", "Small animations"),
        );
        ui.horizontal(|ui| {
            ui.label(t("จำนวนแอปบนแถบ:", "Apps on the bar:"));
            for n in BAR_APP_CHOICES {
                ui.radio_value(&mut bar.max_apps, n, n.to_string());
            }
        });
        ui.horizontal(|ui| {
            ui.label(t("ตำแหน่งแถบ:", "Bar position:"));
            ui.radio_value(&mut bar.bottom, false, t("บน", "Top"));
            ui.radio_value(&mut bar.bottom, true, t("ล่าง", "Bottom"));
        });
    });
}
