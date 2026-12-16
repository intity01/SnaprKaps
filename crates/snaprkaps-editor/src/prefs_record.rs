//! Settings > Record: what a recording starts with and where the clip goes (SNAPR-017), laid
//! out as on the SNAPR-016 board. Size and frame rates live in the recording bar's picks file
//! and apply at once; the rest are `[record]` keys in settings.toml.

use egui::{vec2, Rect, RichText, Sense};
use snaprkaps_settings::{
    NoticeClick, RecordPicks, Settings, COUNTDOWN_CHOICES, GIF_FPS, MP4_FPS, RECORD_SIZES,
};
use windows::Win32::Foundation::HWND;

use super::rows::controls::icons::{self, Icon};
use super::rows::{
    folder_controls, heading_with_help, pop_up, row_at, segmented_numbers, switch, LABEL_W_WIDE,
};
use crate::prefs_bridge::PrefsHost;
use crate::{fields, tokens};

#[path = "prefs_preview.rs"]
mod preview;

pub fn show(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    picks: &mut RecordPicks,
    host: &PrefsHost,
) {
    let before = picks.clone();
    let r = &mut settings.record;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        preview::show(ui, preview_label(picks), r.system_audio, r.mic);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 12.0);
            clip_rows(ui, picks, &mut r.countdown_s);
        });
    });
    ui.add_space(14.0);
    heading_with_help(
        ui,
        "Sound",
        "Uses your Windows default speakers and microphone, or the ones you pick on the bar.",
    );
    ui.add_space(4.0);
    sound_table(ui, &mut r.system_audio, &mut r.mic);
    ui.add_space(14.0);
    let help = "Clips have their own folder, even when auto-save is off.";
    heading_with_help(ui, "Files", help);
    fields::drawn(ui, "record.clips_folder");
    row_at(ui, LABEL_W_WIDE, "Clips folder", |ui| {
        let (folder, usual) = (&mut r.clips_folder, "Videos\\SnaprKaps");
        folder_controls(ui, hwnd, folder, usual, "Choose the clips folder");
    });
    row_at(ui, LABEL_W_WIDE, "Clicking the notice opens", |ui| {
        fields::drawn(ui, "record.notice_click");
        let choices = [
            (NoticeClick::Clip, "The clip"),
            (NoticeClick::Folder, "Its folder"),
        ];
        pop_up(ui, "notice-click", &mut r.notice_click, &choices);
    });
    if *picks != before {
        // The recording bar may have changed its picks since this window opened.
        *picks = on_top_of((host.record_picks)(), &before, picks);
        (host.set_record_picks)(picks.clone());
    }
}

/// `latest` with only what the user just changed here (`before` to `now`) put on top.
fn on_top_of(mut latest: RecordPicks, before: &RecordPicks, now: &RecordPicks) -> RecordPicks {
    if now.size != before.size {
        latest.size = now.size.clone();
    }
    if now.mp4_fps != before.mp4_fps {
        latest.mp4_fps = now.mp4_fps;
    }
    if now.gif_fps != before.gif_fps {
        latest.gif_fps = now.gif_fps;
    }
    latest
}

/// Labels beside the picture end where the wide rows' labels do.
fn clip_rows(ui: &mut egui::Ui, picks: &mut RecordPicks, countdown_s: &mut u32) {
    let column = LABEL_W_WIDE - preview::SIZE.x;
    row_at(ui, column, "Clip size", |ui| {
        let mut now = picks.size.clone().unwrap_or_else(|| "auto".into());
        let was = now.clone();
        let choices = RECORD_SIZES.map(|(key, label)| (key.to_string(), label));
        pop_up(ui, "clip-size", &mut now, &choices);
        if now != was {
            picks.size = Some(now);
        }
    });
    row_at(ui, column, "MP4 frame rate", |ui| {
        fps_choice(ui, &mut picks.mp4_fps, &MP4_FPS);
    });
    row_at(ui, column, "GIF frame rate", |ui| {
        fps_choice(ui, &mut picks.gif_fps, &GIF_FPS);
    });
    row_at(ui, column, "Countdown", |ui| {
        fields::drawn(ui, "record.countdown");
        segmented_numbers(ui, countdown_s, &COUNTDOWN_CHOICES, |s| match s {
            0 => "Off".to_string(),
            s => format!("{s} s"),
        });
    });
}

fn fps_choice(ui: &mut egui::Ui, fps: &mut Option<u32>, choices: &[u32; 2]) {
    let mut now = fps.unwrap_or(choices[0]);
    let was = now;
    segmented_numbers(ui, &mut now, choices, |f| f.to_string());
    if now != was {
        *fps = Some(now);
    }
}

fn preview_label(picks: &RecordPicks) -> String {
    let size = match picks.size.as_deref().unwrap_or("auto") {
        "1080p" => "1920 × 1080",
        "720p" => "1280 × 720",
        "original" => "Full size",
        _ => "Auto size",
    };
    format!("{size} · {} fps", picks.mp4_fps.unwrap_or(MP4_FPS[0]))
}

/// The sources with a switch each: on means recorded from the first second.
fn sound_table(ui: &mut egui::Ui, system: &mut bool, mic: &mut bool) {
    egui::Grid::new("sound")
        .spacing(vec2(24.0, 2.0))
        .min_col_width(200.0)
        .min_row_height(22.0)
        .show(ui, |ui| {
            for title in ["Source", "Record from the start"] {
                ui.label(RichText::new(title).size(12.5).color(tokens::MUTED));
            }
            ui.end_row();
            for (key, name, icon, on) in [
                ("record.system_audio", "System sound", Icon::Speaker, system),
                ("record.mic", "Microphone", Icon::Mic, mic),
            ] {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                    let at = Rect::from_center_size(r.center(), vec2(20.0, 20.0));
                    icons::draw(ui.painter(), at, icon, false, tokens::TEXT);
                    ui.label(name);
                });
                fields::drawn(ui, key);
                switch(ui, on, name);
                ui.end_row();
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_here_keeps_what_was_picked_on_the_bar() {
        let on_bar = RecordPicks {
            format: Some("gif".into()),
            size: Some("720p".into()),
            ..Default::default()
        };
        let before = RecordPicks {
            format: Some("mp4".into()),
            size: Some("1080p".into()),
            ..Default::default()
        };
        let now = RecordPicks {
            mp4_fps: Some(60),
            ..before.clone()
        };
        let saved = on_top_of(on_bar, &before, &now);
        assert_eq!(saved.size.as_deref(), Some("720p"));
        assert_eq!(saved.format.as_deref(), Some("gif"));
        assert_eq!(saved.mp4_fps, Some(60));
    }
}
