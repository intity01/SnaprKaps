//! Individual Settings tabs backed by shared widgets in `prefs_widgets.rs`.

use egui::RichText;
use snaprkaps_settings::{
    can_toggle, is_checked, needs_system_settings_link, status_text, Settings,
};
use windows::Win32::Foundation::HWND;

use crate::dialogs;
use crate::fields;
use crate::prefs_bar::bar_card;
use crate::prefs_bridge::{PrefsHost, PrefsPage};
use crate::prefs_pins::pinned_apps_card;
use crate::prefs_ui::SettingsState;
use crate::prefs_widgets::{borderless_card, frame_card};
use crate::tokens;

pub fn show_capture_bar_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
    host: &PrefsHost,
    thai: bool,
) {
    bar_card(ui, &mut settings.bar, thai);
    ui.add_space(8.0);
    pinned_apps_card(ui, hwnd, settings, &mut st.apps, &*host.open_apps, thai);
    ui.add_space(8.0);
    borderless_card(
        ui,
        &mut st.borderless_status,
        &*host.request_borderless,
        thai,
    );
}

pub fn show_frame_tab(ui: &mut egui::Ui, hwnd: HWND, settings: &mut Settings, thai: bool) {
    frame_card(ui, Some(hwnd), &mut settings.frame, true, thai);
}

pub fn show_autosave_editor_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        let lbl = if thai {
            "บันทึกอัตโนมัติ (auto-save)"
        } else {
            "Auto-save captures"
        };
        fields::drawn(ui, "autosave");
        ui.checkbox(&mut settings.autosave, lbl);
        fields::drawn(ui, "autosave_folder");
        ui.horizontal(|ui| {
            let folder = settings
                .autosave_folder
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| default_folder(thai).into());
            ui.label(RichText::new(folder).monospace().color(tokens::TEXT_2));
            let browse = if thai {
                "เปลี่ยนโฟลเดอร์..."
            } else {
                "Browse..."
            };
            if ui.button(browse).clicked() {
                let title = if thai {
                    "เลือกโฟลเดอร์บันทึกอัตโนมัติ"
                } else {
                    "Choose the auto-save folder"
                };
                if let Some(dir) = dialogs::pick_folder(hwnd, title) {
                    settings.autosave_folder = Some(dir);
                }
            }
        });
        ui.separator();
        let w_lbl = if thai {
            "ความหนาเส้นเริ่มต้น"
        } else {
            "Default stroke width"
        };
        fields::drawn(ui, "width");
        ui.add(egui::Slider::new(&mut settings.width, snaprkaps_settings::WIDTH_RANGE).text(w_lbl));
        fields::drawn(ui, "palette");
        ui.horizontal_wrapped(|ui| {
            ui.label(if thai { "จานสี:" } else { "Palette:" });
            for rgba in &mut settings.palette {
                let mut c =
                    egui::Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
                if ui.color_edit_button_srgba(&mut c).changed() {
                    *rgba = [c.r(), c.g(), c.b(), c.a()];
                }
            }
            let rst = if thai {
                "รีเซ็ตสี"
            } else {
                "Reset"
            };
            if ui.button(rst).clicked() {
                settings.palette = Settings::default().palette;
            }
        });
    });
}

/// What an unset auto-save folder means.
pub fn default_folder(thai: bool) -> &'static str {
    if thai {
        "Pictures\\SnaprKaps (ค่าเริ่มต้น)"
    } else {
        "Pictures\\SnaprKaps (default)"
    }
}

pub fn show_general_tab(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost, thai: bool) {
    tokens::card_frame().show(ui, |ui| {
        let mut checked = is_checked(&st.startup_state);
        let lbl = if thai {
            "เปิด SnaprKaps เมื่อเริ่ม Windows"
        } else {
            "Start SnaprKaps with Windows"
        };
        ui.add_enabled_ui(can_toggle(&st.startup_state), |ui| {
            if ui.checkbox(&mut checked, lbl).changed() {
                st.startup_desired = checked;
                match (host.set_startup)(checked) {
                    Ok(new_state) => st.startup_state = new_state,
                    Err(e) => st.status = Some(Err(e)),
                }
            }
        });
        ui.label(RichText::new(status_text(&st.startup_state, thai)).color(tokens::MUTED));
        if needs_system_settings_link(&st.startup_state) {
            let link = if thai {
                "เปิดหน้า Startup ของ Windows"
            } else {
                "Open Windows Startup Settings"
            };
            if ui.link(link).clicked() {
                (host.open_windows_startup)();
            }
        }
    });
}

pub fn show_about_tab(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost, thai: bool) {
    tokens::card_frame().show(ui, |ui| {
        ui.strong(format!("SnaprKaps {}", host.version));
        ui.label(match (host.is_store, thai) {
            (true, true) => "รุ่น: แพ็กเกจจาก Microsoft Store",
            (true, false) => "Distribution: Microsoft Store package",
            (false, true) => "รุ่น: ตัวติดตั้งสำหรับเดสก์ท็อป",
            (false, false) => "Distribution: Standalone desktop installer",
        });
        ui.add_space(6.0);
        if let Some(p) = &host.settings_path {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(p.display().to_string())
                        .monospace()
                        .color(tokens::TEXT_2),
                );
                let open_lbl = if thai {
                    "เปิดโฟลเดอร์"
                } else {
                    "Open folder"
                };
                if ui.button(open_lbl).clicked() {
                    (host.open_settings_folder)();
                }
            });
        }
        if host.updater_present {
            ui.add_space(8.0);
            let upd_lbl = if thai {
                "ตรวจสอบอัปเดต"
            } else {
                "Check for updates"
            };
            if ui.button(upd_lbl).clicked() {
                if let Err(e) = (host.launch_updater)() {
                    st.status = Some(Err(e));
                }
            }
        }
        ui.separator();
        let setup_lbl = if thai {
            "เริ่มตัวช่วยตั้งค่าใหม่อีกครั้ง"
        } else {
            "Run setup wizard again"
        };
        if ui.button(setup_lbl).clicked() {
            st.switch_to = Some(PrefsPage::Setup);
        }
    });
}
