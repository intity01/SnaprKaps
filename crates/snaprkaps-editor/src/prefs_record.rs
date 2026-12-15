//! Settings > Record: what a recording starts with and where the clip goes (SNAPR-017).
//! Size and frame rates live in the recording bar's picks file and apply at once; the rest
//! are `[record]` keys in settings.toml.

use egui::RichText;
use snaprkaps_settings::{
    NoticeClick, RecordPicks, Settings, COUNTDOWN_CHOICES, GIF_FPS, MP4_FPS, RECORD_SIZES,
};
use windows::Win32::Foundation::HWND;

use crate::prefs_bridge::PrefsHost;
use crate::{dialogs, fields, tokens};

/// Width of the label column (tokens: settings.label_column_px).
pub const LABEL_W: f32 = 140.0;

/// One labelled row: the label in its column, the control after it.
pub fn row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [LABEL_W, 22.0],
            egui::Label::new(RichText::new(label).color(tokens::TEXT_2)).truncate(),
        );
        add(ui);
    });
}

pub fn show(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    picks: &mut RecordPicks,
    host: &PrefsHost,
) {
    let before = picks.clone();
    tokens::card_frame().show(ui, |ui| {
        ui.strong("Clip");
        row(ui, "Size", |ui| {
            let now = picks.size.clone().unwrap_or_else(|| "auto".into());
            for (key, label) in RECORD_SIZES {
                if ui.selectable_label(now == key, label).clicked() {
                    picks.size = Some(key.into());
                }
            }
            ui.label(RichText::new("MP4 and GIF").color(tokens::MUTED));
        });
        row(ui, "MP4 frame rate", |ui| {
            fps_choice(ui, &mut picks.mp4_fps, &MP4_FPS);
        });
        row(ui, "GIF frame rate", |ui| {
            fps_choice(ui, &mut picks.gif_fps, &GIF_FPS);
        });
        row(ui, "Clips folder", |ui| {
            fields::drawn(ui, "record.clips_folder");
            let r = &mut settings.record;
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
    ui.add_space(8.0);
    tokens::card_frame().show(ui, |ui| {
        ui.strong("Starting and finishing");
        let r = &mut settings.record;
        row(ui, "Sound at start", |ui| {
            fields::drawn(ui, "record.system_audio");
            ui.checkbox(&mut r.system_audio, "Computer sound");
            fields::drawn(ui, "record.mic");
            ui.checkbox(&mut r.mic, "Microphone");
        });
        row(ui, "Countdown", |ui| {
            fields::drawn(ui, "record.countdown");
            for s in COUNTDOWN_CHOICES {
                let label = if s == 0 {
                    "Off".to_string()
                } else {
                    format!("{s} s")
                };
                ui.selectable_value(&mut r.countdown_s, s, label);
            }
        });
        row(ui, "Clicking the notice", |ui| {
            fields::drawn(ui, "record.notice_click");
            ui.selectable_value(&mut r.notice_click, NoticeClick::Clip, "Plays the clip");
            ui.selectable_value(&mut r.notice_click, NoticeClick::Folder, "Opens its folder");
        });
        ui.label(
            RichText::new("You can still switch sound on or off on the recording bar.")
                .color(tokens::MUTED),
        );
    });
    if *picks != before {
        (host.set_record_picks)(picks.clone());
    }
}

fn fps_choice(ui: &mut egui::Ui, fps: &mut Option<u32>, choices: &[u32; 2]) {
    let now = fps.unwrap_or(choices[0]);
    for f in choices {
        if ui.selectable_label(now == *f, format!("{f} fps")).clicked() {
            *fps = Some(*f);
        }
    }
}
