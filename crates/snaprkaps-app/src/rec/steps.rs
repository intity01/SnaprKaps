//! What the recording bar holds in each step: ready, countdown, recording, saving, saved.

use snaprkaps_core::glass_icon::Icon;
use snaprkaps_overlay::glass::{Face, Tone};
use snaprkaps_record::{format_elapsed, RecordFormat};

use super::bar_cmd::{BarCmd, BarPhase, BarViewState, Done};
use super::sheet::{Measure, Row, Sheet, What};

/// GIF recordings warn (the clock turns red and shows the limit) after this long...
pub const GIF_WARN_MS: u64 = 30_000;
/// ...and stop and save on their own at this length.
pub const GIF_MAX_MS: u64 = 60_000;

/// The bar for `view`.
pub fn bar(view: &BarViewState, measure: Measure<'_>) -> Sheet {
    let mut row = Row::new(measure);
    match (view.phase, &view.done) {
        (BarPhase::Setup, _) => ready(&mut row, view),
        (BarPhase::Countdown, _) => {
            row.grip();
            row.say("Get ready", "");
            let back = Some(BarCmd::Cancel);
            row.words("Cancel", None, Tone::Plain, "Back to the settings", back);
            row.shortcut("Esc");
            row.key(None, "Start now", "Skip the countdown", BarCmd::Start);
            row.shortcut("Enter");
        }
        (BarPhase::Recording, _) => recording(&mut row, view),
        (
            BarPhase::Done,
            Some(Done::Saved {
                length_ms,
                picture_opens,
                trouble,
            }),
        ) => {
            let picture = row.add(60.0, What::Picture);
            (picture.name, picture.cmd) = if *picture_opens {
                ("Open the clip".into(), Some(BarCmd::OpenClip))
            } else {
                ("Show in folder".into(), Some(BarCmd::OpenFolder))
            };
            let kind = view.format.label();
            let mut note = format!("{} · {kind}", format_elapsed(*length_ms));
            if let Some(trouble) = trouble {
                note = format!("{note} · {trouble}");
            }
            row.say("Clip saved", &note);
            row.separator();
            let folder = BarCmd::OpenFolder;
            row.icon(Icon::Folder, Tone::Plain, "Open folder", folder);
            let open = Some(BarCmd::OpenClip);
            row.words("Open", None, Tone::Plain, "Open the clip", open);
            row.icon(Icon::Close, Tone::Plain, "Close", BarCmd::Close);
        }
        (BarPhase::Done, Some(Done::Failed { next_step, detail })) => {
            row.grip();
            row.say("Clip not saved", next_step).name = detail.clone();
            row.separator();
            row.icon(Icon::Close, Tone::Plain, "Close", BarCmd::Close);
        }
        (BarPhase::Saving | BarPhase::Done, _) => {
            row.grip();
            row.say("Saving…", "");
        }
    }
    row.finish()
}

fn ready(row: &mut Row<'_>, view: &BarViewState) {
    row.grip();
    let target = if view.window {
        Icon::Window
    } else {
        Icon::Region
    };
    let name = if view.target_label.is_empty() {
        "Change target".to_string()
    } else {
        format!("Change target · {}", view.target_label)
    };
    row.icon(target, Tone::Plain, name, BarCmd::Reselect);
    row.separator();
    let mp4 = view.format == RecordFormat::Mp4;
    let pick = BarCmd::SelectFormat;
    row.track(&[
        (
            None,
            "MP4",
            "MP4 video with audio",
            mp4,
            pick(RecordFormat::Mp4),
        ),
        (
            None,
            "GIF",
            "Animated GIF, up to 60 s",
            !mp4,
            pick(RecordFormat::Gif),
        ),
    ]);
    row.words(
        &format!("{} · {}", view.size.label(false), view.fps),
        Some(Icon::Chevron),
        Tone::Plain,
        "Size and frame rate",
        Some(BarCmd::OpenVideoMenu),
    );
    row.separator();
    if mp4 {
        let (icon, tone, state) = on_off(view.audio.system, Icon::Speaker, Icon::SpeakerOff);
        let name = device_name("System sound", state, view.system_device.as_deref());
        row.icon(icon, tone, name, BarCmd::ToggleSystemAudio);
        row.right_click(BarCmd::OpenSystemDevices);
        let (icon, tone, state) = on_off(view.audio.mic, Icon::Mic, Icon::MicOff);
        let name = device_name("Microphone", state, view.mic_device.as_deref());
        row.icon(icon, tone, name, BarCmd::ToggleMicAudio);
        row.right_click(BarCmd::OpenMicDevices);
        row.separator();
    }
    if view.low_disk {
        let name = "Too little free space on the clips disk to record";
        row.words("Low disk space", None, Tone::Plain, name, None);
    } else {
        row.key(None, "Record", "", BarCmd::Start);
    }
    row.icon(Icon::Close, Tone::Plain, "Cancel", BarCmd::Cancel);
    row.shortcut("Esc");
}

fn on_off(on: bool, yes: Icon, no: Icon) -> (Icon, Tone, &'static str) {
    if on {
        (yes, Tone::On, "on")
    } else {
        (no, Tone::Off, "off")
    }
}

fn device_name(what: &str, state: &str, device: Option<&str>) -> String {
    let device = device.map(str::trim).filter(|d| !d.is_empty());
    let device = device.map(|d| format!(" · {d}")).unwrap_or_default();
    format!("{what}: {state}{device} · right-click to choose")
}

fn recording(row: &mut Row<'_>, view: &BarViewState) {
    let mp4 = view.format == RecordFormat::Mp4;
    row.grip();
    let warn = !mp4 && view.elapsed_ms >= GIF_WARN_MS;
    let mut words = format_elapsed(view.elapsed_ms);
    if warn {
        words = format!("{words} / {}", format_elapsed(GIF_MAX_MS));
    }
    let w = 8.0 + 10.0 + 9.0 + (row.measure)(&words, Face::Clock) + 10.0;
    let clock = What::Clock {
        words,
        paused: view.paused,
        warn,
    };
    let part = row.add(w.ceil(), clock);
    if warn {
        part.name = "A GIF stops and saves by itself at one minute".into();
    }
    if mp4 && (view.audio.system || view.audio.mic) {
        row.add(46.0, What::Meter).name = "Sound level".into();
    }
    row.separator();
    let (icon, tone, name) = if view.paused {
        (Icon::Play, Tone::On, "Resume")
    } else {
        (Icon::Pause, Tone::Plain, "Pause")
    };
    row.icon(icon, tone, name, BarCmd::TogglePause);
    let tone = if view.draw_on { Tone::On } else { Tone::Plain };
    row.icon(Icon::Pen, tone, "Draw on screen", BarCmd::ToggleDraw);
    if mp4 && view.audio.mic {
        let (icon, tone, _) = on_off(!view.mic_muted, Icon::Mic, Icon::MicOff);
        let name = if view.mic_muted {
            "Unmute mic"
        } else {
            "Mute mic"
        };
        row.icon(icon, tone, name, BarCmd::ToggleMicMute);
    }
    row.separator();
    row.key(Some(Icon::Stop), "Stop", "Stop and save", BarCmd::Stop);
    if view.trash_armed {
        row.armed("Discard?", "Click again to discard", BarCmd::Discard);
    } else {
        let name = "Discard (don't save)";
        row.icon(Icon::Trash, Tone::Plain, name, BarCmd::Discard);
    }
}

#[cfg(test)]
#[path = "steps_tests.rs"]
pub mod tests;
