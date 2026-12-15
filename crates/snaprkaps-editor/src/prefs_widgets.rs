//! Shared card widgets reused by both the Setup Wizard and Settings tabs.

use egui::RichText;
use snaprkaps_settings::{
    FrameAspect, FrameBg, FrameSettings, CORNER_RANGE, PADDING_RANGE, SHADOW_RANGE,
    WALLPAPER_BLUR_RANGE,
};
use windows::Win32::Foundation::HWND;

use crate::fields;
use crate::frame_preview::draw_frame_preview;
use crate::prefs_ui::rows::{card, check, heading, row, segmented, slide};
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
        field(ui, full_controls, "", |ui| draw_frame_preview(ui, style));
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
    if full_controls && !compact {
        heading(ui, "Frame");
    }
    let mut cb = None;
    field(ui, full_controls && !compact, "", |ui| {
        cb = Some(check(ui, &mut style.enabled, enabled_lbl));
    });
    if let Some(cb) = cb.filter(|_| compact) {
        cb.on_hover_text(if thai {
            "มีผลกับภาพนี้เท่านั้น ใส่กรอบตอนคัดลอกหรือบันทึก"
        } else {
            "For this picture only; applied at Copy and Save"
        });
    }
    fields::drawn(ui, "frame.aspect");
    // Settings lines these up in its label column; Setup and the editor's panel are narrow.
    let wide = full_controls && !compact;
    let say = |th: &'static str, en: &'static str| if thai { th } else { en };
    field(ui, wide, say("สัดส่วน", "Shape"), |ui| {
        let choices = [
            (FrameAspect::Auto, say("อัตโนมัติ", "Auto")),
            (FrameAspect::Ratio16x9, "16:9"),
            (FrameAspect::Ratio4x3, "4:3"),
            (FrameAspect::Ratio1x1, "1:1"),
        ];
        segmented(ui, &mut style.aspect, &choices);
    });
    fields::drawn(ui, "frame.background");
    field(
        ui,
        wide,
        say("พื้นหลัง", "Background"),
        |ui| {
            ui.vertical(|ui| {
                frame_swatches::show(ui, hwnd, &mut style.background, full_controls, thai);
            });
        },
    );
    if !full_controls {
        return;
    }
    fields::drawn(ui, "frame.wallpaper_blur");
    if matches!(style.background, FrameBg::Wallpaper | FrameBg::Image(_)) {
        let blur = egui::Slider::new(&mut style.wallpaper_blur, WALLPAPER_BLUR_RANGE);
        slider(ui, wide, say("เบลอพื้นหลัง", "Blur"), blur.suffix(" px"));
    }
    fields::drawn(ui, "frame.corner_radius");
    let corners = egui::Slider::new(&mut style.corner_radius, CORNER_RANGE);
    slider(ui, wide, say("มุมโค้ง", "Corners"), corners);
    fields::drawn(ui, "frame.padding");
    let padding = egui::Slider::new(&mut style.padding, PADDING_RANGE);
    slider(ui, wide, say("ขอบ", "Padding"), padding);
    fields::drawn(ui, "frame.shadow");
    let shadow = egui::Slider::new(&mut style.shadow, SHADOW_RANGE).fixed_decimals(2);
    slider(ui, wide, say("เงา", "Shadow"), shadow);
    fields::drawn(ui, "frame.window_bar");
    field(ui, wide, "", |ui| {
        let label = say("แถบหัวหน้าต่าง", "Window bar");
        check(ui, &mut style.window_bar, label);
    });
}

/// A control in the label column when there is room for one, otherwise on its own.
fn field(ui: &mut egui::Ui, wide: bool, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    if wide {
        row(ui, label, add);
    } else {
        add(ui);
    }
}

fn slider(ui: &mut egui::Ui, wide: bool, label: &str, slider: egui::Slider<'_>) {
    let slider = if wide { slider } else { slider.text(label) };
    field(ui, wide, label, |ui| {
        ui.scope(|ui| slide(ui, slider));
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
