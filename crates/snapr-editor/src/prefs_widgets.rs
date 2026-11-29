//! Shared card widgets reused by both the Setup Wizard and Settings tabs.

use std::collections::BTreeSet;

use egui::RichText;
use snapr_settings::{FrameAspect, FrameBg, Settings, GRADIENT_PRESETS};
use windows::Win32::Foundation::HWND;

use crate::dialogs;
use crate::frame_preview::draw_frame_preview;
use crate::prefs_bridge::AppCandidate;
use crate::tokens;

pub fn pinned_apps_card(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    apps: &mut Vec<AppCandidate>,
    refresh: &dyn Fn() -> Vec<AppCandidate>,
    show_chips: bool,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.strong(if thai {
                "แอปที่ปักหมุด (pinned_apps)"
            } else {
                "Pinned Apps"
            });
            if ui
                .button(if thai {
                    "รีเฟรช"
                } else {
                    "Refresh"
                })
                .clicked()
            {
                *apps = refresh();
            }
            if ui
                .button(if thai {
                    "เพิ่มไฟล์ .exe..."
                } else {
                    "Add .exe..."
                })
                .clicked()
            {
                if let Some(p) = dialogs::pick_exe(hwnd, "Select application (.exe)") {
                    if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                        let lower = name.to_ascii_lowercase();
                        if !settings.pinned_apps.contains(&lower) {
                            settings.pinned_apps.push(lower);
                        }
                    }
                }
            }
        });
        ui.label(
            RichText::new(if thai {
                "แอปที่ปักหมุดจะแสดงเป็นตัวเลือกด่วนในโหมดจับภาพเฉพาะแอป"
            } else {
                "Pinned apps appear first when picking an app window in the Capture Bar."
            })
            .color(tokens::MUTED),
        );
        if show_chips && !settings.pinned_apps.is_empty() {
            ui.add_space(4.0);
            let len = settings.pinned_apps.len();
            let mut swap_idx = None;
            let mut remove = None;
            for (i, exe) in settings.pinned_apps.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(exe).monospace());
                    if i > 0 && ui.small_button("↑").clicked() {
                        swap_idx = Some((i - 1, i));
                    }
                    if i + 1 < len && ui.small_button("↓").clicked() {
                        swap_idx = Some((i, i + 1));
                    }
                    if ui.small_button("×").clicked() {
                        remove = Some(i);
                    }
                });
            }
            if let Some((a, b)) = swap_idx {
                settings.pinned_apps.swap(a, b);
            }
            if let Some(i) = remove {
                settings.pinned_apps.remove(i);
            }
        }
        ui.add_space(6.0);
        let mut seen = BTreeSet::new();
        for app in apps.iter() {
            if !seen.insert(app.exe_name.clone()) {
                continue;
            }
            let mut on = settings.pinned_apps.contains(&app.exe_name);
            let label = format!("{} ({})", app.display_name, app.exe_name);
            if ui.checkbox(&mut on, label).changed() {
                if on {
                    settings.pinned_apps.push(app.exe_name.clone());
                } else {
                    settings.pinned_apps.retain(|x| x != &app.exe_name);
                }
            }
        }
    });
}

pub fn frame_card(
    ui: &mut egui::Ui,
    hwnd: Option<HWND>,
    settings: &mut Settings,
    full_controls: bool,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        ui.checkbox(
            &mut settings.frame.enabled,
            if thai {
                "ใส่กรอบพื้นหลังแบบ Recordly อัตโนมัติหลังจับภาพ"
            } else {
                "Enable Recordly-style capture frame"
            },
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(if thai {
                "สัดส่วน:"
            } else {
                "Aspect:"
            });
            for (asp, lbl) in [
                (FrameAspect::Auto, "Auto"),
                (FrameAspect::Ratio16x9, "16:9"),
                (FrameAspect::Ratio4x3, "4:3"),
                (FrameAspect::Ratio1x1, "1:1"),
            ] {
                ui.selectable_value(&mut settings.frame.aspect, asp, lbl);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(if thai {
                "พื้นหลัง:"
            } else {
                "Background:"
            });
            for &(id, _, _) in GRADIENT_PRESETS {
                let sel = settings.frame.background == FrameBg::Gradient(id.into());
                if ui.selectable_label(sel, id).clicked() {
                    settings.frame.background = FrameBg::Gradient(id.into());
                }
            }
            if full_controls {
                let solid_sel = matches!(settings.frame.background, FrameBg::Solid(_));
                if ui.selectable_label(solid_sel, "Solid").clicked() && !solid_sel {
                    settings.frame.background = FrameBg::Solid([32, 36, 48, 255]);
                }
                let blur_sel = matches!(settings.frame.background, FrameBg::Blur);
                if ui.selectable_label(blur_sel, "Blur").clicked() {
                    settings.frame.background = FrameBg::Blur;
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
                        if let Some(p) = dialogs::pick_image(owner, "Choose background image") {
                            settings.frame.background = FrameBg::Image(p);
                        }
                    }
                }
            }
        });
        if full_controls {
            if let FrameBg::Solid(ref mut rgba) = settings.frame.background {
                let mut c =
                    egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
                if ui.color_edit_button_srgba(&mut c).changed() {
                    *rgba = [c.r(), c.g(), c.b(), c.a()];
                }
            }
            ui.add(
                egui::Slider::new(&mut settings.frame.corner_radius, 0..=48).text(if thai {
                    "ความโค้งมุม"
                } else {
                    "Corner radius"
                }),
            );
            ui.add(
                egui::Slider::new(&mut settings.frame.padding, 0..=160).text(if thai {
                    "ระยะขอบ"
                } else {
                    "Padding"
                }),
            );
            ui.add(
                egui::Slider::new(&mut settings.frame.shadow, 0.0_f32..=1.0_f32).text(if thai {
                    "ความเข้มเงา"
                } else {
                    "Shadow"
                }),
            );
            ui.checkbox(
                &mut settings.frame.window_bar,
                if thai {
                    "แถบจุดหัวหน้าต่าง (macOS style)"
                } else {
                    "Window bar dots"
                },
            );
        }
        ui.add_space(6.0);
        draw_frame_preview(ui, settings);
    });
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
