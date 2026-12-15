//! Settings > Record: what a recording starts with and where the clip goes (SNAPR-017).
//! Size and frame rates live in the recording bar's picks file and apply at once; the rest
//! are `[record]` keys in settings.toml.

use egui::{
    vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind,
};
use snaprkaps_settings::{
    NoticeClick, RecordPicks, Settings, COUNTDOWN_CHOICES, GIF_FPS, MP4_FPS, RECORD_SIZES,
};
use windows::Win32::Foundation::HWND;

use crate::prefs_bridge::PrefsHost;
use crate::prefs_ui::rows::{card, check, row, segmented};
use crate::{dialogs, fields, tokens};

pub fn show(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    picks: &mut RecordPicks,
    host: &PrefsHost,
) {
    let before = picks.clone();
    card(ui, |ui| {
        ui.strong("Clip");
        ui.horizontal_top(|ui| {
            preview(ui, picks, settings.record.countdown_s);
            ui.vertical(|ui| clip_rows(ui, picks));
        });
    });
    ui.add_space(8.0);
    card(ui, |ui| {
        ui.strong("Starting and finishing");
        let r = &mut settings.record;
        row(ui, "Sound at start", |ui| {
            fields::drawn(ui, "record.system_audio");
            check(ui, &mut r.system_audio, "System sound");
            ui.add_space(8.0);
            fields::drawn(ui, "record.mic");
            check(ui, &mut r.mic, "Microphone");
        });
        row(ui, "", |ui| {
            ui.label(
                RichText::new("Sound can still be switched on the recording bar.")
                    .color(tokens::MUTED),
            );
        });
        row(ui, "Countdown", |ui| {
            fields::drawn(ui, "record.countdown");
            let names = COUNTDOWN_CHOICES.map(|s| match s {
                0 => "Off".to_string(),
                s => format!("{s} seconds"),
            });
            let choices: Vec<_> = COUNTDOWN_CHOICES
                .into_iter()
                .zip(names.iter().map(String::as_str))
                .collect();
            segmented(ui, &mut r.countdown_s, &choices);
        });
        row(ui, "Clicking the notice", |ui| {
            fields::drawn(ui, "record.notice_click");
            let choices = [
                (NoticeClick::Clip, "Opens the file"),
                (NoticeClick::Folder, "Shows it in its folder"),
            ];
            segmented(ui, &mut r.notice_click, &choices);
        });
        row(ui, "Clips folder", |ui| {
            fields::drawn(ui, "record.clips_folder");
            let shown = r.clips_folder.as_ref().map_or_else(
                || "Videos\\SnaprKaps (default)".to_string(),
                |p| p.display().to_string(),
            );
            ui.label(RichText::new(shown).monospace().color(tokens::TEXT_2));
            if ui.button("Browse...").clicked() {
                if let Some(dir) = dialogs::pick_folder(hwnd, "Choose the clips folder") {
                    r.clips_folder = Some(dir);
                }
            }
            if r.clips_folder.is_some() && ui.button("Use default").clicked() {
                r.clips_folder = None;
            }
        });
    });
    if *picks != before {
        (host.set_record_picks)(picks.clone());
    }
}

fn clip_rows(ui: &mut egui::Ui, picks: &mut RecordPicks) {
    row(ui, "Size", |ui| {
        let mut now = picks.size.clone().unwrap_or_else(|| "auto".into());
        let was = now.clone();
        let choices = RECORD_SIZES.map(|(key, label)| (key.to_string(), label));
        segmented(ui, &mut now, &choices);
        if now != was {
            picks.size = Some(now);
        }
        ui.label(RichText::new("MP4 and GIF").color(tokens::MUTED));
    });
    row(ui, "MP4 frame rate", |ui| {
        fps_choice(ui, &mut picks.mp4_fps, &MP4_FPS);
    });
    row(ui, "GIF frame rate", |ui| {
        fps_choice(ui, &mut picks.gif_fps, &GIF_FPS);
    });
}

/// A small picture of a recording with the chosen size, frame rate and countdown.
fn preview(ui: &mut egui::Ui, picks: &RecordPicks, countdown_s: u32) {
    let (r, _) = ui.allocate_exact_size(vec2(196.0, 112.0), Sense::hover());
    let p = ui.painter();
    let round = CornerRadius::same(8);
    p.rect_filled(r, round, Color32::from_rgb(0x55, 0x62, 0x93));
    let area = Rect::from_min_size(r.min + vec2(24.0, 14.0), vec2(148.0, 70.0));
    p.rect_filled(area, 0.0, Color32::from_rgb(0x6E, 0x7C, 0xAE));
    let edge = Stroke::new(1.5_f32, tokens::ACCENT);
    p.rect_stroke(area, 0.0, edge, StrokeKind::Outside);
    if countdown_s > 0 {
        let font = FontId::proportional(34.0);
        p.text(
            area.center(),
            Align2::CENTER_CENTER,
            countdown_s,
            font,
            Color32::WHITE,
        );
    } else {
        p.circle_filled(area.center(), 9.0, tokens::ERROR);
    }
    let size = picks.size.as_deref().unwrap_or("auto");
    let name = RECORD_SIZES.iter().find(|(key, _)| *key == size);
    let label = format!(
        "{} · {} fps",
        name.map_or("Auto", |(_, name)| name),
        picks.mp4_fps.unwrap_or(MP4_FPS[0])
    );
    let text = p.layout_no_wrap(label, FontId::monospace(11.0), Color32::WHITE);
    let at = r.right_bottom() - vec2(14.0, 8.0) - text.size();
    let chip = Rect::from_min_size(at, text.size()).expand2(vec2(6.0, 2.0));
    p.rect_filled(
        chip,
        CornerRadius::same(4),
        Color32::from_rgb(0x18, 0x1C, 0x29),
    );
    p.galley(at, text, Color32::WHITE);
}

fn fps_choice(ui: &mut egui::Ui, fps: &mut Option<u32>, choices: &[u32; 2]) {
    let mut now = fps.unwrap_or(choices[0]);
    let was = now;
    let names = choices.map(|f| format!("{f} fps"));
    segmented(
        ui,
        &mut now,
        &[(choices[0], &names[0]), (choices[1], &names[1])],
    );
    if now != was {
        *fps = Some(now);
    }
}
