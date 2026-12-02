//! Shared card widgets reused by both the Setup Wizard and Settings tabs.

use egui::RichText;
use snaprkaps_settings::{
    FrameAspect, FrameBg, FrameSettings, CORNER_RANGE, GRADIENT_PRESETS, PADDING_RANGE,
    SHADOW_RANGE,
};
use windows::Win32::Foundation::HWND;

use crate::dialogs;
use crate::fields;
use crate::frame_preview::draw_frame_preview;
use crate::tokens;

pub fn frame_card(
    ui: &mut egui::Ui,
    hwnd: Option<HWND>,
    style: &mut FrameSettings,
    full_controls: bool,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        frame_controls(ui, hwnd, style, full_controls, thai);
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
    thai: bool,
) {
    fields::drawn(ui, "frame.enabled");
    ui.checkbox(
        &mut style.enabled,
        if thai {
            "ใส่กรอบพื้นหลังอัตโนมัติหลังจับภาพ"
        } else {
            "Frame every capture"
        },
    );
    ui.add_space(4.0);
    fields::drawn(ui, "frame.aspect");
    ui.horizontal(|ui| {
        ui.label(if thai {
            "สัดส่วน:"
        } else {
            "Aspect:"
        });
        for (asp, lbl) in [
            (
                FrameAspect::Auto,
                if thai {
                    "อัตโนมัติ"
                } else {
                    "Auto"
                },
            ),
            (FrameAspect::Ratio16x9, "16:9"),
            (FrameAspect::Ratio4x3, "4:3"),
            (FrameAspect::Ratio1x1, "1:1"),
        ] {
            ui.selectable_value(&mut style.aspect, asp, lbl);
        }
    });
    fields::drawn(ui, "frame.background");
    ui.horizontal_wrapped(|ui| {
        ui.label(if thai {
            "พื้นหลัง:"
        } else {
            "Background:"
        });
        for &(id, _, _) in GRADIENT_PRESETS {
            let sel = style.background == FrameBg::Gradient(id.into());
            if ui.selectable_label(sel, gradient_name(id, thai)).clicked() {
                style.background = FrameBg::Gradient(id.into());
            }
        }
        if full_controls {
            let solid_sel = matches!(style.background, FrameBg::Solid(_));
            if ui
                .selectable_label(
                    solid_sel,
                    if thai {
                        "สีเดียว"
                    } else {
                        "Solid"
                    },
                )
                .clicked()
                && !solid_sel
            {
                style.background = FrameBg::Solid([32, 36, 48, 255]);
            }
            let blur_sel = matches!(style.background, FrameBg::Blur);
            if ui
                .selectable_label(blur_sel, if thai { "เบลอ" } else { "Blur" })
                .clicked()
            {
                style.background = FrameBg::Blur;
            }
            if let Some(owner) = hwnd {
                if ui
                    .button(if thai {
                        "รูปภาพ..."
                    } else {
                        "Image..."
                    })
                    .clicked()
                {
                    let title = if thai {
                        "เลือกภาพพื้นหลัง"
                    } else {
                        "Choose a background image"
                    };
                    if let Some(p) = dialogs::pick_image(owner, title) {
                        style.background = FrameBg::Image(p);
                    }
                }
            }
        }
    });
    if full_controls {
        if let FrameBg::Solid(ref mut rgba) = style.background {
            let mut c = egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
            if ui.color_edit_button_srgba(&mut c).changed() {
                *rgba = [c.r(), c.g(), c.b(), c.a()];
            }
        }
        fields::drawn(ui, "frame.corner_radius");
        ui.add(
            egui::Slider::new(&mut style.corner_radius, CORNER_RANGE).text(if thai {
                "ความโค้งมุม"
            } else {
                "Corner radius"
            }),
        );
        fields::drawn(ui, "frame.padding");
        ui.add(
            egui::Slider::new(&mut style.padding, PADDING_RANGE).text(if thai {
                "ระยะขอบ"
            } else {
                "Padding"
            }),
        );
        fields::drawn(ui, "frame.shadow");
        ui.add(
            egui::Slider::new(&mut style.shadow, SHADOW_RANGE).text(if thai {
                "ความเข้มเงา"
            } else {
                "Shadow"
            }),
        );
        fields::drawn(ui, "frame.window_bar");
        ui.checkbox(
            &mut style.window_bar,
            if thai {
                "แถบจุดหัวหน้าต่าง (macOS style)"
            } else {
                "Window bar dots"
            },
        );
    }
}

/// A gradient's name on screen; the file stores its id.
fn gradient_name(id: &str, thai: bool) -> &str {
    let (th, en) = match id {
        "slate_dusk" => ("ชนวนยามค่ำ", "Slate dusk"),
        "graphite_mist" => ("หมอกกราไฟต์", "Graphite mist"),
        "midnight_steel" => ("เหล็กเที่ยงคืน", "Midnight steel"),
        "warm_charcoal" => ("ถ่านอุ่น", "Warm charcoal"),
        "deep_pine" => ("สนเข้ม", "Deep pine"),
        "copper_dusk" => ("ทองแดงยามค่ำ", "Copper dusk"),
        "ash_linen" => ("ลินินเทา", "Ash linen"),
        _ => (id, id),
    };
    if thai {
        th
    } else {
        en
    }
}

pub fn borderless_card(
    ui: &mut egui::Ui,
    status: &mut Option<Result<String, String>>,
    request: &dyn Fn() -> Result<(), String>,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        let heading = if thai {
            "สิทธิ์จับภาพหน้าต่างแบบไร้ขอบ (Windows 11)"
        } else {
            "Borderless Window Capture Permission (Windows 11)"
        };
        let desc = if thai {
            "เมื่อเปิดสิทธิ์นี้ Windows จะไม่ใส่กรอบสีเหลืองรอบหน้าต่างระหว่างจับภาพเฉพาะแอป"
        } else {
            "Allows Windows Graphics Capture to capture windows without the yellow border."
        };
        ui.strong(heading);
        ui.label(RichText::new(desc).color(tokens::TEXT_2));
        ui.horizontal(|ui| {
            let btn = if thai {
                "ขอสิทธิ์ไร้กรอบจาก Windows"
            } else {
                "Grant borderless access"
            };
            if ui.button(btn).clicked() {
                let ok_msg = if thai {
                    "อัปเดตสิทธิ์แล้ว"
                } else {
                    "Access updated"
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
