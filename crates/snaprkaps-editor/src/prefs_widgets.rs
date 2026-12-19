//! The frame's controls in Setup and in the editor's Frame panel, and Setup's yellow border
//! card. Settings draws its own in `prefs_frame.rs` and `prefs_tabs.rs`.

use egui::RichText;
use snaprkaps_settings::{FrameAspect, FrameSettings};

use crate::fields;
use crate::frame_preview::draw_frame_preview;
use crate::prefs_ui::rows::{card, check, heading, segmented};
use crate::{frame_swatches, tokens};

pub fn frame_card(ui: &mut egui::Ui, style: &mut FrameSettings, thai: bool) {
    let say = |th: &'static str, en: &'static str| if thai { th } else { en };
    card(ui, |ui| {
        fields::drawn(ui, "frame.enabled");
        let label = say("ใส่กรอบอัตโนมัติ", "Frame every capture");
        check(ui, &mut style.enabled, label);
        fields::drawn(ui, "frame.aspect");
        let choices = [
            (FrameAspect::Auto, say("อัตโนมัติ", "Auto")),
            (FrameAspect::Ratio16x9, "16:9"),
            (FrameAspect::Ratio4x3, "4:3"),
            (FrameAspect::Ratio1x1, "1:1"),
        ];
        segmented(ui, &mut style.aspect, &choices);
        fields::drawn(ui, "frame.background");
        ui.vertical(|ui| frame_swatches::show(ui, &mut style.background, thai));
        ui.add_space(6.0);
        draw_frame_preview(ui, style);
    });
}

pub fn borderless_card(
    ui: &mut egui::Ui,
    status: &mut Option<Result<String, String>>,
    request: &dyn Fn() -> Result<(), String>,
    thai: bool,
) {
    card(ui, |ui| {
        let title = if thai {
            "สิทธิ์จับภาพหน้าต่างแบบไร้ขอบ (Windows 11)"
        } else {
            "Yellow border"
        };
        let desc = if thai {
            "เมื่อเปิดสิทธิ์นี้ Windows จะไม่ใส่กรอบสีเหลืองรอบหน้าต่างระหว่างจับภาพเฉพาะแอป"
        } else {
            "Windows draws a yellow border around a window while it is captured. Windows 11 lets you turn it off."
        };
        heading(ui, title);
        ui.label(RichText::new(desc).color(tokens::TEXT_2));
        ui.horizontal(|ui| {
            let btn = if thai {
                "ขอสิทธิ์ไร้กรอบจาก Windows"
            } else {
                "Hide the yellow border Windows adds"
            };
            if ui.button(btn).clicked() {
                let ok_msg = if thai {
                    "อัปเดตสิทธิ์แล้ว"
                } else {
                    "Windows will leave the border out"
                };
                *status = Some(request().map(|()| ok_msg.into()));
            }
            if let Some(res) = status {
                match res {
                    Ok(m) => ui.colored_label(tokens::OK, m),
                    Err(e) => ui.colored_label(tokens::WARN, e),
                };
            }
        });
    });
}
