//! 4-step Setup Wizard (A2 theme, EN/TH, live Recordly frame preview, no blocking network calls).

use egui::RichText;
use snapr_settings::{
    can_toggle, is_checked, needs_system_settings_link, status_text, Settings, StartupState,
};
use windows::Win32::Foundation::HWND;

use crate::dialogs;
use crate::prefs_bridge::{AppCandidate, PrefsHost};
use crate::prefs_keys::{show_single_global_row, KeyManagerState};
use crate::prefs_slots::KeySlot;
use crate::prefs_widgets::{frame_card, pinned_apps_card};
use crate::tokens;

pub struct SetupState {
    pub step: usize,
    pub start_with_windows: bool,
    pub startup_state: StartupState,
    pub apps: Vec<AppCandidate>,
    pub borderless_status: Option<Result<String, String>>,
    pub error: Option<String>,
    pub finished: bool,
}

impl SetupState {
    pub fn new(host: &PrefsHost) -> Self {
        let startup_state = host.startup_state.clone();
        Self {
            step: 0,
            start_with_windows: is_checked(&startup_state),
            startup_state,
            apps: (host.open_apps)(),
            borderless_status: None,
            error: None,
            finished: false,
        }
    }
}

pub fn show(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SetupState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) -> bool {
    km.poll(host);
    let mut finish_clicked = false;

    ui.horizontal(|ui| {
        let title = if thai {
            "ตั้งค่า snapr ครั้งแรก"
        } else {
            "Welcome to snapr"
        };
        ui.heading(RichText::new(title).color(tokens::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let titles = if thai {
                ["4. บันทึกอัตโนมัติ", "3. กรอบภาพ", "2. แอปที่ปักหมุด", "1. ปุ่มลัด"]
            } else {
                ["4. Auto-save", "3. Frame", "2. Apps", "1. Shortcut"]
            };
            for (rev_i, label) in titles.iter().enumerate() {
                let idx = 3 - rev_i;
                let active = st.step == idx;
                let color = if active {
                    tokens::ACCENT
                } else {
                    tokens::MUTED
                };
                if ui
                    .selectable_label(active, RichText::new(*label).color(color))
                    .clicked()
                {
                    st.step = idx;
                }
            }
        });
    });
    ui.separator();
    ui.add_space(6.0);

    egui::ScrollArea::vertical()
        .max_height(405.0)
        .show(ui, |ui| match st.step {
            0 => step_shortcut(ui, settings, km, host, thai),
            1 => step_apps(ui, hwnd, settings, st, host, thai),
            2 => frame_card(ui, None, settings, false, thai),
            _ => step_autosave(ui, hwnd, settings, st, host, thai),
        });

    ui.add_space(8.0);
    ui.separator();
    ui.horizontal(|ui| {
        if st.step > 0
            && ui
                .button(if thai {
                    "ย้อนกลับ"
                } else {
                    "Back"
                })
                .clicked()
        {
            st.step -= 1;
        }
        if let Some(err) = &st.error {
            ui.colored_label(tokens::ERROR, err);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if st.step < 3 {
                let lbl = if thai { "ถัดไป" } else { "Next" };
                if ui.add(tokens::accent_button(lbl)).clicked() {
                    st.step += 1;
                }
            } else {
                let lbl = if thai {
                    "เริ่มใช้งาน snapr"
                } else {
                    "Start using snapr"
                };
                if ui.add(tokens::accent_button(lbl)).clicked() {
                    finish_clicked = true;
                }
            }
        });
    });
    finish_clicked
}

fn step_shortcut(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        let heading = if thai {
            "เลือกปุ่มลัดหลักสำหรับจับภาพหน้าจอ"
        } else {
            "Choose your main capture shortcut"
        };
        let desc = if thai {
            "กดปุ่ม \"ลองกด\" แล้วลองกดคีย์ลัดจริง เพื่อยืนยันว่า Windows ส่งปุ่มถึง snapr"
        } else {
            "Click Try and press the shortcut to verify Windows delivers it to snapr."
        };
        ui.strong(heading);
        ui.label(RichText::new(desc).color(tokens::TEXT_2));
        ui.add_space(8.0);
        show_single_global_row(
            ui,
            KeySlot::Hotkey,
            "Capture shortcut",
            "ปุ่มลัดจับภาพ",
            settings,
            km,
            host,
            thai,
        );
        if let Some(err) = &km.record_error {
            ui.colored_label(tokens::ERROR, err);
        }
    });
}

fn step_apps(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SetupState,
    host: &PrefsHost,
    thai: bool,
) {
    pinned_apps_card(
        ui,
        hwnd,
        settings,
        &mut st.apps,
        &*host.open_apps,
        false,
        thai,
    );
    ui.add_space(8.0);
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
                st.borderless_status = Some((host.request_borderless)().map(|()| ok_msg.into()));
            }
            if let Some(res) = &st.borderless_status {
                match res {
                    Ok(m) => ui.colored_label(tokens::OK, m),
                    Err(e) => ui.colored_label(tokens::WARN, e),
                };
            }
        });
    });
}

fn step_autosave(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SetupState,
    host: &PrefsHost,
    thai: bool,
) {
    tokens::card_frame().show(ui, |ui| {
        let lbl = if thai {
            "บันทึกภาพลงโฟลเดอร์อัตโนมัติทุกครั้งที่จับภาพ"
        } else {
            "Auto-save every capture to folder"
        };
        ui.checkbox(&mut settings.autosave, lbl);
        ui.horizontal(|ui| {
            let folder = settings
                .autosave_folder
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Pictures\\snapr".into());
            ui.label(RichText::new(folder).monospace().color(tokens::TEXT_2));
            let browse = if thai {
                "เลือกโฟลเดอร์..."
            } else {
                "Browse..."
            };
            if ui.button(browse).clicked() {
                if let Some(dir) = dialogs::pick_folder(hwnd, "Choose auto-save folder") {
                    settings.autosave_folder = Some(dir);
                }
            }
        });
    });
    ui.add_space(8.0);
    tokens::card_frame().show(ui, |ui| {
        let mut checked = st.start_with_windows;
        let lbl = if thai {
            "เปิด snapr อัตโนมัติเมื่อเริ่ม Windows"
        } else {
            "Start snapr with Windows"
        };
        ui.add_enabled_ui(can_toggle(&st.startup_state), |ui| {
            if ui.checkbox(&mut checked, lbl).changed() {
                st.start_with_windows = checked;
            }
        });
        ui.label(RichText::new(status_text(&st.startup_state, thai)).color(tokens::MUTED));
        if needs_system_settings_link(&st.startup_state) {
            let link = if thai {
                "เปิดการตั้งค่า Startup ของ Windows"
            } else {
                "Open Windows Startup Settings"
            };
            if ui.link(link).clicked() {
                (host.open_windows_startup)();
            }
        }
    });
}
