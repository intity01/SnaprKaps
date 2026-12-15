//! Shared card widgets reused by both the Setup Wizard and Settings tabs.

use egui::RichText;
use snaprkaps_settings::{
    FrameAspect, FrameBg, FrameSettings, CORNER_RANGE, PADDING_RANGE, SHADOW_RANGE,
    WALLPAPER_BLUR_RANGE,
};
use windows::Win32::Foundation::HWND;

use crate::fields;
use crate::frame_preview::draw_frame_preview;
use crate::prefs_ui::rows::{card, check};
use crate::{frame_swatches, tokens};

pub fn frame_card(
    ui: &mut egui::Ui,
    hwnd: Option<HWND>,
    style: &mut FrameSettings,
    full_controls: bool,
    thai: bool,
) {
    card(ui, |ui| {
        frame_controls(ui, hwnd, style, full_controls, false, thai);
        ui.add_space(6.0);
        draw_frame_preview(ui, style);
    });
}

/// The frame's options, shared by Setup, Settings and the editor's Frame panel.
pub fn frame_controls(
    ui: &mut egui::Ui,
    hwnd: Option<HWND>,
    style: &mut FrameSettings,
    full_controls: bool,
    compact: bool,
    thai: bool,
) {
    fields::drawn(ui, "frame.enabled");
    let enabled_lbl = match (compact, thai) {
        (true, true) => "เปิดกรอบ",
        (true, false) => "Enable",
        (false, true) => "ใส่กรอบอัตโนมัติ",
        (false, false) => "Frame every capture",
    };
    let cb = check(ui, &mut style.enabled, enabled_lbl);
    if compact {
        cb.on_hover_text(if thai {
            "มีผลกับภาพนี้เท่านั้น ใส่กรอบตอนคัดลอกหรือบันทึก"
        } else {
            "For this picture only; applied at Copy and Save"
        });
    }
    ui.add_space(4.0);
    fields::drawn(ui, "frame.aspect");
    ui.horizontal(|ui| {
        for (asp, lbl) in [
            (FrameAspect::Auto, "Auto"),
            (FrameAspect::Ratio16x9, "16:9"),
            (FrameAspect::Ratio4x3, "4:3"),
            (FrameAspect::Ratio1x1, "1:1"),
        ] {
            let r = ui.selectable_value(&mut style.aspect, asp, lbl);
            if asp == FrameAspect::Auto {
                r.on_hover_text(if thai {
                    "สัดส่วนอัตโนมัติตามภาพ"
                } else {
                    "Match capture aspect"
                });
            }
        }
    });
    ui.add_space(2.0);
    fields::drawn(ui, "frame.background");
    frame_swatches::show(ui, hwnd, &mut style.background, full_controls, thai);
    if full_controls {
        fields::drawn(ui, "frame.wallpaper_blur");
        if matches!(style.background, FrameBg::Wallpaper | FrameBg::Image(_)) {
            ui.add_space(4.0);
            ui.add(
                egui::Slider::new(&mut style.wallpaper_blur, WALLPAPER_BLUR_RANGE)
                    .suffix(" px")
                    .text(if thai {
                        "เบลอพื้นหลัง"
                    } else {
                        "Blur"
                    }),
            );
        }
        ui.add_space(4.0);
        fields::drawn(ui, "frame.corner_radius");
        ui.add(
            egui::Slider::new(&mut style.corner_radius, CORNER_RANGE).text(if thai {
                "มุมโค้ง"
            } else {
                "Radius"
            }),
        );
        fields::drawn(ui, "frame.padding");
        ui.add(
            egui::Slider::new(&mut style.padding, PADDING_RANGE).text(if thai {
                "ขอบ"
            } else {
                "Padding"
            }),
        );
        fields::drawn(ui, "frame.shadow");
        ui.add(
            egui::Slider::new(&mut style.shadow, SHADOW_RANGE).text(if thai {
                "เงา"
            } else {
                "Shadow"
            }),
        );
        fields::drawn(ui, "frame.window_bar");
        check(
            ui,
            &mut style.window_bar,
            if thai {
                "แถบหัวหน้าต่าง"
            } else {
                "Window bar"
            },
        );
    }
}

pub fn borderless_card(
    ui: &mut egui::Ui,
    status: &mut Option<Result<String, String>>,
    request: &dyn Fn() -> Result<(), String>,
    thai: bool,
) {
    card(ui, |ui| {
        let heading = if thai {
            "สิทธิ์จับภาพหน้าต่างแบบไร้ขอบ (Windows 11)"
        } else {
            "Yellow border"
        };
        let desc = if thai {
            "เมื่อเปิดสิทธิ์นี้ Windows จะไม่ใส่กรอบสีเหลืองรอบหน้าต่างระหว่างจับภาพเฉพาะแอป"
        } else {
            "Windows draws a yellow border around a window while it is captured. Windows 11 lets you turn it off."
        };
        ui.strong(heading);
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
