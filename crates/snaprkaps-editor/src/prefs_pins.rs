//! Pinned apps, in Setup and in Settings: every app that is pinned or open, by name and icon,
//! with a switch. Pinned ones stand first, in the order they have on the capture bar.

use std::path::Path;

use egui::{vec2, Align2, ColorImage, CornerRadius, Rect, Sense, TextureHandle};
use egui::{RichText, TextureOptions};
use snaprkaps_settings::Settings;
use windows::Win32::Foundation::HWND;

use crate::prefs_bridge::{AppCandidate, AppPicture, PrefsHost};
use crate::prefs_ui::rows::controls::icons::Icon;
use crate::prefs_ui::rows::{card, heading_with, icon_only, switch};
use crate::{dialogs, fields, tokens};

const ICON: f32 = 28.0;
const ROW_H: f32 = 46.0;
const GAP: f32 = 28.0;
/// Below this width (Setup) the apps stand in one column.
const TWO_COLUMNS: f32 = 600.0;

/// What a row asks for: its app pinned or not, or moved along the pinned ones.
enum Change {
    Pin(String),
    Unpin(usize),
    Swap(usize, usize),
}

pub fn pinned_apps_card(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    apps: &mut Vec<AppCandidate>,
    host: &PrefsHost,
) {
    card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        heading_with(ui, "Pinned apps", |ui| {
            if ui.button("Add app").clicked() {
                add_from_file(hwnd, settings, apps, host);
            }
            if icon_only(ui, Icon::Refresh, "Look for open apps again", true).clicked() {
                *apps = (host.open_apps)();
            }
        });
        let help = "They come first on the bar while they are open.";
        ui.label(RichText::new(help).size(13.0).color(tokens::MUTED));
        fields::drawn(ui, "pinned_apps");
        ui.add_space(4.0);

        // A pinned app that is not open still has a name and an icon.
        for exe in &settings.pinned_apps {
            if !apps.iter().any(|a| a.exe_name.eq_ignore_ascii_case(exe)) {
                let mut app = (host.describe_app)(Path::new(exe));
                app.exe_name = exe.clone();
                apps.push(app);
            }
        }
        if let Some(change) = grid(ui, &settings.pinned_apps, apps) {
            apply(&mut settings.pinned_apps, change);
        }
    });
}

fn apply(pinned: &mut Vec<String>, change: Change) {
    match change {
        Change::Pin(exe) => pinned.push(exe),
        Change::Unpin(at) => drop(pinned.remove(at)),
        Change::Swap(a, b) => pinned.swap(a, b),
    }
}

fn add_from_file(
    hwnd: HWND,
    settings: &mut Settings,
    apps: &mut Vec<AppCandidate>,
    host: &PrefsHost,
) {
    let Some(path) = dialogs::pick_exe(hwnd, "Select an application (.exe)") else {
        return;
    };
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return;
    };
    let exe = name.to_ascii_lowercase();
    if !apps.iter().any(|a| a.exe_name.eq_ignore_ascii_case(&exe)) {
        let mut app = (host.describe_app)(&path);
        app.exe_name = exe.clone();
        apps.push(app);
    }
    if !settings.pinned_apps.contains(&exe) {
        settings.pinned_apps.push(exe);
    }
}

/// Each program once: the pinned ones in their order, then the others, with the place each
/// pinned one has in the list.
pub fn in_bar_order<'a>(
    pinned: &[String],
    apps: &'a [AppCandidate],
) -> Vec<(Option<usize>, &'a AppCandidate)> {
    let mut rows: Vec<(Option<usize>, &AppCandidate)> = Vec::new();
    for app in apps {
        let same = |a: &str| a.eq_ignore_ascii_case(&app.exe_name);
        if !rows.iter().any(|(_, a)| same(&a.exe_name)) {
            rows.push((pinned.iter().position(|p| same(p)), app));
        }
    }
    rows.sort_by_key(|(at, _)| at.unwrap_or(usize::MAX));
    rows
}

fn grid(ui: &mut egui::Ui, pinned: &[String], apps: &[AppCandidate]) -> Option<Change> {
    let mut change = None;
    let columns = if ui.available_width() >= TWO_COLUMNS {
        2
    } else {
        1
    };
    let width = (ui.available_width() - GAP * (columns as f32 - 1.0)) / columns as f32;
    ui.spacing_mut().item_spacing.y = 0.0;
    for line in in_bar_order(pinned, apps).chunks(columns) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (at, app) in line {
                change = app_row(ui, width, *at, pinned.len(), app).or(change.take());
            }
        });
    }
    change
}

fn app_row(
    ui: &mut egui::Ui,
    width: f32,
    at: Option<usize>,
    pinned: usize,
    app: &AppCandidate,
) -> Option<Change> {
    let (r, _) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::hover());
    ui.painter()
        .hline(r.x_range(), r.bottom() - 0.5, (1.0, tokens::LINE));
    let mut change = None;
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    let row = egui::UiBuilder::new().max_rect(r).layout(layout);
    ui.scope_builder(row, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let name = &app.display_name;
        let mut on = at.is_some();
        if switch(ui, &mut on, &format!("Pin {name}")).changed() {
            change = Some(match at {
                Some(at) => Change::Unpin(at),
                None => Change::Pin(app.exe_name.to_ascii_lowercase()),
            });
        }
        if let Some(at) = at.filter(|_| pinned > 1) {
            ui.add_space(8.0);
            let last = at + 1 == pinned;
            if icon_only(ui, Icon::Right, &format!("Move {name} later"), !last).clicked() {
                change = Some(Change::Swap(at, at + 1));
            }
            if icon_only(ui, Icon::Left, &format!("Move {name} earlier"), at > 0).clicked() {
                change = Some(Change::Swap(at - 1, at));
            }
        }
        let icon = Rect::from_min_size(r.left_center() - vec2(0.0, ICON / 2.0), vec2(ICON, ICON));
        draw_icon(ui, icon, app);
        let room = ui.available_width() - ICON - 11.0 - 8.0;
        let text = egui::WidgetText::from(name.as_str()).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            room.max(20.0),
            egui::TextStyle::Body,
        );
        let left = egui::pos2(icon.right() + 11.0, r.center().y - text.size().y / 2.0);
        ui.painter().galley(left, text, tokens::TEXT);
    });
    change
}

/// The app's icon, or its first letter on a plain tile when it has none.
pub fn draw_icon(ui: &egui::Ui, r: Rect, app: &AppCandidate) {
    let round = CornerRadius::same((r.width() * 0.28) as u8);
    if let Some(picture) = &app.icon {
        let texture = texture(ui, &app.exe_name, picture);
        egui::Image::new(&texture)
            .corner_radius(round)
            .paint_at(ui, r);
        return;
    }
    ui.painter().rect_filled(r, round, tokens::CONTROL_LINE);
    let letter = app.display_name.chars().next().unwrap_or('?');
    let font = egui::FontId::proportional(r.height() * 0.5);
    let letter = letter.to_uppercase().to_string();
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        letter,
        font,
        tokens::TEXT,
    );
}

fn texture(ui: &egui::Ui, exe: &str, picture: &AppPicture) -> TextureHandle {
    let id = egui::Id::new(("app-icon", exe));
    let held = ui.ctx().data(|d| d.get_temp::<TextureHandle>(id));
    held.unwrap_or_else(|| {
        let pixels = ColorImage::from_rgba_premultiplied(
            [picture.width as usize, picture.height as usize],
            &picture.rgba,
        );
        let loaded = ui.ctx().load_texture(exe, pixels, TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, loaded.clone()));
        loaded
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(exe: &str) -> AppCandidate {
        AppCandidate {
            exe_name: exe.into(),
            display_name: exe.into(),
            icon: None,
        }
    }

    fn names(pinned: &[String], apps: &[AppCandidate]) -> Vec<String> {
        let rows = in_bar_order(pinned, apps);
        rows.iter().map(|(_, a)| a.exe_name.clone()).collect()
    }

    #[test]
    fn pins_keep_order_and_stand_before_the_open_apps() {
        let apps = ["a.exe", "B.exe", "a.exe", "c.exe", "d.exe"].map(app);
        let mut pinned = vec!["c.exe".to_string(), "b.exe".to_string()];
        assert_eq!(names(&pinned, &apps), ["c.exe", "B.exe", "a.exe", "d.exe"]);

        apply(&mut pinned, Change::Swap(0, 1));
        assert_eq!(pinned, ["b.exe", "c.exe"]);
        apply(&mut pinned, Change::Pin("a.exe".into()));
        apply(&mut pinned, Change::Unpin(0));
        assert_eq!(pinned, ["c.exe", "a.exe"]);
        assert_eq!(names(&pinned, &apps), ["c.exe", "a.exe", "B.exe", "d.exe"]);
    }
}
