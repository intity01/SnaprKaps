//! Standard About tab for SnaprKaps (`sakudone.studio`): publisher identity, version &
//! diagnostic copy, offline privacy guarantee, links, third-party licenses, and tools.

use egui::{ColorImage, RichText, TextureHandle, TextureOptions};
use windows::Win32::Foundation::HWND;

use crate::about_meta::{
    format_system_info, APP_NAME, COPYRIGHT, LICENSE_SPDX, THIRD_PARTY_NOTICES, URL_GITHUB,
    URL_ISSUES, URL_PRIVACY,
};
use crate::prefs_bridge::{PrefsHost, PrefsPage};
use crate::prefs_ui::fonts::semibold;
use crate::prefs_ui::rows::card;
use crate::prefs_ui::SettingsState;
use crate::tokens;

const ABOUT_ICON_PNG: &[u8] = include_bytes!("../../../assets/icon/snaprkaps-about.png");

#[derive(Default)]
pub struct AboutUiState {
    pub show_licenses: bool,
    pub copied_info: bool,
    icon: Option<TextureHandle>,
}

impl AboutUiState {
    fn icon_texture(&mut self, ctx: &egui::Context) -> Option<&TextureHandle> {
        if self.icon.is_none() {
            if let Some((w, h, rgba)) = snaprkaps_annotate::png::decode_rgba(ABOUT_ICON_PNG) {
                let img = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
                self.icon =
                    Some(ctx.load_texture("snaprkaps-about-icon", img, TextureOptions::LINEAR));
            }
        }
        self.icon.as_ref()
    }
}

pub fn show_about_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    st: &mut SettingsState,
    host: &PrefsHost,
    thai: bool,
) {
    identity_card(ui, st, thai);
    ui.add_space(8.0);
    version_and_links_card(ui, hwnd, st, host, thai);
    ui.add_space(8.0);
    license_card(ui, st, host, thai);
    ui.add_space(8.0);
    tools_card(ui, st, host, thai);
}

fn identity_card(ui: &mut egui::Ui, st: &mut SettingsState, thai: bool) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            if let Some(tex) = st.about.icon_texture(ui.ctx()) {
                ui.image(egui::load::SizedTexture::new(
                    tex.id(),
                    egui::vec2(48.0, 48.0),
                ));
                ui.add_space(6.0);
            }
            ui.vertical(|ui| {
                ui.label(semibold(ui, APP_NAME, 17.0).color(tokens::TEXT));
                let tagline = if thai {
                    "เครื่องมือจับภาพหน้าจอที่เร็วและออฟไลน์ 100% สำหรับ Windows 11"
                } else {
                    "Fast, offline screenshot tool for Windows 11"
                };
                ui.label(RichText::new(tagline).color(tokens::TEXT_2));
                ui.label(RichText::new(COPYRIGHT).small().color(tokens::MUTED));
            });
        });
    });
}

fn version_and_links_card(
    ui: &mut egui::Ui,
    hwnd: HWND,
    st: &mut SettingsState,
    host: &PrefsHost,
    thai: bool,
) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            let arch = std::env::consts::ARCH;
            let version = format!("v{} ({}) · Windows {arch}", host.version, host.build);
            ui.label(semibold(ui, version, 14.0).color(tokens::TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let copy_lbl = match (st.about.copied_info, thai) {
                    (true, true) => "คัดลอกแล้ว",
                    (true, false) => "Copied",
                    (false, true) => "คัดลอกข้อมูลรุ่น",
                    (false, false) => "Copy version info",
                };
                if ui.button(copy_lbl).clicked() {
                    let info = format_system_info(host.version, host.build, host.is_store);
                    if snaprkaps_clipboard::copy_text(hwnd, &info).is_ok() {
                        st.about.copied_info = true;
                    }
                }
            });
        });
        ui.label(
            RichText::new(match (host.is_store, thai) {
                (true, true) => "แพ็กเกจ: Microsoft Store",
                (true, false) => "Distribution: Microsoft Store package",
                (false, true) => "แพ็กเกจ: แอปเดสก์ท็อป นอก Microsoft Store",
                (false, false) => "Distribution: Desktop app, outside the Microsoft Store",
            })
            .color(tokens::TEXT_2),
        );
        ui.add_space(4.0);
        let offline_msg = if thai {
            "ออฟไลน์ 100%: SnaprKaps ไม่มีโค้ดเชื่อมต่อเน็ตและไม่ส่งข้อมูลออกนอกเครื่อง"
        } else {
            "Offline 100%: SnaprKaps has no network code and sends no telemetry."
        };
        ui.colored_label(tokens::OK, offline_msg);
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.link("GitHub").clicked() {
                (host.open_url)(URL_GITHUB);
            }
            ui.label(RichText::new("·").color(tokens::MUTED));
            let issue_lbl = if thai {
                "แจ้งปัญหา"
            } else {
                "Report an issue"
            };
            if ui.link(issue_lbl).clicked() {
                (host.open_url)(URL_ISSUES);
            }
            ui.label(RichText::new("·").color(tokens::MUTED));
            let priv_lbl = if thai {
                "ความเป็นส่วนตัวและความปลอดภัย"
            } else {
                "Privacy & Security"
            };
            if ui.link(priv_lbl).clicked() {
                (host.open_url)(URL_PRIVACY);
            }
        });
    });
}

fn license_card(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost, thai: bool) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            let lic_lbl = if thai {
                format!("สัญญาอนุญาต: {LICENSE_SPDX}")
            } else {
                format!("License: {LICENSE_SPDX}")
            };
            ui.label(lic_lbl);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn = match (st.about.show_licenses, thai) {
                    (true, true) => "ซ่อนสัญญาอนุญาต",
                    (true, false) => "Hide open-source licenses",
                    (false, true) => "ดูสัญญาอนุญาตโอเพนซอร์ส",
                    (false, false) => "View open-source licenses",
                };
                if ui.button(btn).clicked() {
                    st.about.show_licenses = !st.about.show_licenses;
                }
            });
        });
        if st.about.show_licenses {
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("about-notices")
                .max_height(150.0)
                .show(ui, |ui| {
                    for n in THIRD_PARTY_NOTICES {
                        ui.horizontal(|ui| {
                            if ui.link(n.name).clicked() {
                                (host.open_url)(n.url);
                            }
                            ui.label(RichText::new(n.license).small().color(tokens::TEXT_2));
                        });
                    }
                });
        }
    });
}

fn tools_card(ui: &mut egui::Ui, st: &mut SettingsState, host: &PrefsHost, thai: bool) {
    card(ui, |ui| {
        if let Some(p) = &host.settings_path {
            ui.horizontal_wrapped(|ui| {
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
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if host.updater_present {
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
            let setup_lbl = if thai {
                "เริ่มตัวช่วยตั้งค่าใหม่อีกครั้ง"
            } else {
                "Run setup wizard again"
            };
            if ui.button(setup_lbl).clicked() {
                st.switch_to = Some(PrefsPage::Setup);
            }
        });
    });
}
