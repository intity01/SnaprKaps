//! Pinned apps, in Setup and in Settings: what is pinned (reorder, remove) and the open apps to
//! pick from, each with its icon.

use std::collections::BTreeSet;

use egui::{ColorImage, RichText, TextureHandle, TextureOptions};
use snaprkaps_settings::Settings;
use windows::Win32::Foundation::HWND;

use crate::dialogs;
use crate::fields;
use crate::prefs_bridge::{AppCandidate, AppPicture};
use crate::prefs_ui::rows::{card, heading};
use crate::tokens;

const ICON: f32 = 16.0;

pub fn pinned_apps_card(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    apps: &mut Vec<AppCandidate>,
    refresh: &dyn Fn() -> Vec<AppCandidate>,
    thai: bool,
) {
    let pick = |th: &'static str, en: &'static str| if thai { th } else { en };
    card(ui, |ui| {
        ui.horizontal(|ui| {
            heading(ui, pick("แอปที่ปักหมุด", "Pinned apps"));
            if ui.button(pick("รีเฟรช", "Refresh")).clicked() {
                *apps = refresh();
            }
            if ui.button(pick("เพิ่มไฟล์ .exe...", "Add .exe...")).clicked() {
                add_from_file(hwnd, settings, thai);
            }
        });
        ui.label(
            RichText::new(pick(
                "แอปที่ปักหมุดขึ้นบนแถบจับภาพก่อน ตามลำดับนี้ เมื่อแอปเปิดอยู่",
                "Pinned apps come first on the capture bar, in this order, while they are open.",
            ))
            .size(13.0)
            .color(tokens::MUTED),
        );
        fields::drawn(ui, "pinned_apps");
        pinned_rows(ui, settings, apps);
        ui.add_space(6.0);
        open_rows(ui, settings, apps);
    });
}

fn add_from_file(hwnd: HWND, settings: &mut Settings, thai: bool) {
    let title = if thai {
        "เลือกแอป (.exe)"
    } else {
        "Select an application (.exe)"
    };
    let Some(path) = dialogs::pick_exe(hwnd, title) else {
        return;
    };
    if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
        let lower = name.to_ascii_lowercase();
        if !settings.pinned_apps.contains(&lower) {
            settings.pinned_apps.push(lower);
        }
    }
}

fn pinned_rows(ui: &mut egui::Ui, settings: &mut Settings, apps: &[AppCandidate]) {
    if settings.pinned_apps.is_empty() {
        return;
    }
    ui.add_space(4.0);
    let len = settings.pinned_apps.len();
    let mut swap = None;
    let mut remove = None;
    for (i, exe) in settings.pinned_apps.iter().enumerate() {
        ui.horizontal(|ui| {
            let open = apps.iter().find(|a| a.exe_name.eq_ignore_ascii_case(exe));
            icon(ui, exe, open.and_then(|a| a.icon.as_ref()));
            ui.label(RichText::new(exe).monospace());
            if i > 0 && ui.small_button("↑").clicked() {
                swap = Some((i - 1, i));
            }
            if i + 1 < len && ui.small_button("↓").clicked() {
                swap = Some((i, i + 1));
            }
            if ui.small_button("×").clicked() {
                remove = Some(i);
            }
        });
    }
    if let Some((a, b)) = swap {
        settings.pinned_apps.swap(a, b);
    }
    if let Some(i) = remove {
        settings.pinned_apps.remove(i);
    }
}

fn open_rows(ui: &mut egui::Ui, settings: &mut Settings, apps: &[AppCandidate]) {
    let mut seen = BTreeSet::new();
    for app in apps {
        if !seen.insert(app.exe_name.clone()) {
            continue;
        }
        ui.horizontal(|ui| {
            let mut on = settings.pinned_apps.contains(&app.exe_name);
            let changed = ui.checkbox(&mut on, "").changed();
            icon(ui, &app.exe_name, app.icon.as_ref());
            ui.label(format!("{} ({})", app.display_name, app.exe_name));
            if changed && on {
                settings.pinned_apps.push(app.exe_name.clone());
            } else if changed {
                settings.pinned_apps.retain(|x| x != &app.exe_name);
            }
        });
    }
}

/// The app's icon, or an empty space of the same size so the names stay in a column.
fn icon(ui: &mut egui::Ui, exe: &str, picture: Option<&AppPicture>) {
    let size = egui::vec2(ICON, ICON);
    let Some(picture) = picture else {
        ui.allocate_space(size);
        return;
    };
    let id = egui::Id::new(("app-icon", exe));
    let held = ui.ctx().data(|d| d.get_temp::<TextureHandle>(id));
    let texture = held.unwrap_or_else(|| {
        let pixels = ColorImage::from_rgba_premultiplied(
            [picture.width as usize, picture.height as usize],
            &picture.rgba,
        );
        let loaded = ui.ctx().load_texture(exe, pixels, TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, loaded.clone()));
        loaded
    });
    ui.add(egui::Image::new(&texture).fit_to_exact_size(size));
}
