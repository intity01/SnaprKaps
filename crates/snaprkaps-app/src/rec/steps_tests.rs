use snaprkaps_record::{AudioConfig, InkTool, RecordSize};

use super::super::bar_cmd::{DeviceMenu, Menu};
use super::super::panels::panel;
use super::super::sheet::Part;
use super::*;

/// A bar that is ready to record, with the sounds of the mock-up.
pub fn ready_view() -> BarViewState {
    BarViewState {
        phase: BarPhase::Setup,
        target_label: "1280 × 720".into(),
        window: false,
        format: RecordFormat::Mp4,
        fps: 30,
        size: RecordSize::Auto,
        audio: AudioConfig {
            system: true,
            mic: false,
        },
        system_device: None,
        mic_device: None,
        mic_muted: false,
        mic_level_milli: 0,
        elapsed_ms: 0,
        paused: false,
        draw_on: false,
        tool: InkTool::Pen,
        color_idx: 0,
        thai: false,
        menu: None,
        system_level_milli: 0,
        low_disk: false,
        trash_armed: false,
        done: None,
    }
}

pub fn in_phase(phase: BarPhase) -> BarViewState {
    BarViewState {
        phase,
        elapsed_ms: 12_400,
        ..ready_view()
    }
}

pub fn saved_view() -> BarViewState {
    BarViewState {
        done: Some(Done::Saved {
            length_ms: 12_400,
            picture_opens: true,
            trouble: None,
        }),
        ..in_phase(BarPhase::Done)
    }
}

pub fn failed_view() -> BarViewState {
    BarViewState {
        done: Some(Done::Failed {
            next_step: "The clips folder is missing. Choose another in Settings > Record.".into(),
            detail: "MFCreateSinkWriter: 0x80070003".into(),
        }),
        ..in_phase(BarPhase::Done)
    }
}

fn measure(s: &str, _: Face) -> f32 {
    s.chars().count() as f32 * 7.0
}

fn commands(sheet: &Sheet) -> Vec<BarCmd> {
    sheet.parts.iter().filter_map(|p| p.cmd).collect()
}

fn find(sheet: &Sheet, cmd: BarCmd) -> &Part {
    let part = sheet.parts.iter().find(|p| p.cmd == Some(cmd));
    part.expect("the part is on the bar")
}

#[test]
fn rec_bar_steps_ready_holds_every_choice_of_the_mock_up() {
    let pick = BarCmd::SelectFormat;
    let sheet = bar(&ready_view(), &measure);
    assert_eq!(
        commands(&sheet),
        [
            BarCmd::Reselect,
            pick(RecordFormat::Mp4),
            pick(RecordFormat::Gif),
            BarCmd::OpenVideoMenu,
            BarCmd::ToggleSystemAudio,
            BarCmd::ToggleMicAudio,
            BarCmd::Start,
            BarCmd::Cancel,
        ]
    );
    let sound = find(&sheet, BarCmd::ToggleSystemAudio);
    assert_eq!(sound.more, Some(BarCmd::OpenSystemDevices));
    let mic = find(&sheet, BarCmd::ToggleMicAudio);
    assert_eq!(mic.more, Some(BarCmd::OpenMicDevices));
    let gif = BarViewState {
        format: RecordFormat::Gif,
        ..ready_view()
    };
    let silent = commands(&bar(&gif, &measure));
    assert!(!silent.contains(&BarCmd::ToggleMicAudio), "a GIF is silent");
}

#[test]
fn rec_bar_steps_low_disk_takes_the_record_key_away() {
    let view = BarViewState {
        low_disk: true,
        ..ready_view()
    };
    assert!(!commands(&bar(&view, &measure)).contains(&BarCmd::Start));
}

#[test]
fn rec_bar_steps_countdown_can_be_left_or_skipped() {
    let sheet = bar(&in_phase(BarPhase::Countdown), &measure);
    assert_eq!(commands(&sheet), [BarCmd::Cancel, BarCmd::Start]);
    assert_eq!(find(&sheet, BarCmd::Cancel).key, "Esc");
}

#[test]
fn rec_bar_steps_recording_holds_its_controls() {
    let mut view = in_phase(BarPhase::Recording);
    view.audio.mic = true;
    let all = [
        BarCmd::TogglePause,
        BarCmd::ToggleDraw,
        BarCmd::ToggleMicMute,
        BarCmd::Stop,
        BarCmd::Discard,
    ];
    assert_eq!(commands(&bar(&view, &measure)), all);
    view.trash_armed = true;
    let armed = bar(&view, &measure);
    let words = |p: &Part| matches!(&p.what, What::Button { words, .. } if words == "Discard?");
    assert!(words(find(&armed, BarCmd::Discard)));
}

#[test]
fn rec_bar_steps_gif_clock_warns_before_the_limit() {
    let mut view = in_phase(BarPhase::Recording);
    view.format = RecordFormat::Gif;
    let clock = |view: &BarViewState| {
        let sheet = bar(view, &measure);
        let found = sheet.parts.iter().find_map(|p| match &p.what {
            What::Clock { words, warn, .. } => Some((words.clone(), *warn)),
            _ => None,
        });
        found.expect("clock")
    };
    view.elapsed_ms = GIF_WARN_MS - 1;
    assert!(!clock(&view).1);
    view.elapsed_ms = GIF_WARN_MS;
    let (words, warn) = clock(&view);
    assert!(warn && words.contains(" / "), "{words}");
}

#[test]
fn rec_bar_steps_panels_offer_sizes_rates_devices_and_tools() {
    let mut view = ready_view();
    assert!(panel(&view, &measure).is_none());
    view.menu = Some(Menu::Video);
    let video = commands(&panel(&view, &measure).expect("video menu"));
    for size in super::super::bar_cmd::SIZES {
        assert!(video.contains(&BarCmd::SelectSize(size)));
    }
    for fps in RecordFormat::Mp4.fps_options() {
        assert!(video.contains(&BarCmd::SelectFps(fps)));
    }
    view.menu = Some(Menu::Devices(DeviceMenu {
        loopback: false,
        names: vec!["USB microphone".into()],
        selected: Some(0),
    }));
    let devices = commands(&panel(&view, &measure).expect("device list"));
    assert_eq!(devices, [BarCmd::PickDevice(0), BarCmd::PickDevice(1)]);
    let mut live = in_phase(BarPhase::Recording);
    live.draw_on = true;
    let tools = commands(&panel(&live, &measure).expect("drawing row"));
    assert_eq!(tools.len(), 4 + 5 + 2);
}

#[test]
fn rec_bar_steps_parts_stand_inside_their_glass_without_touching() {
    let mut views = vec![ready_view(), saved_view(), failed_view()];
    let steps = [BarPhase::Countdown, BarPhase::Recording, BarPhase::Saving];
    views.extend(steps.map(in_phase));
    for view in views {
        let sheet = bar(&view, &measure);
        for pair in sheet.parts.windows(2) {
            let (a, b) = (&pair[0].area, &pair[1].area);
            assert!(a.x + a.w <= b.x + 0.01, "{:?}", view.phase);
        }
        let last = sheet.parts.last().expect("parts").area;
        assert!(last.x + last.w <= sheet.w, "{:?}", view.phase);
    }
}

#[test]
fn saved_bar_offers_the_clip_its_folder_and_close() {
    let sheet = bar(&saved_view(), &measure);
    let all = [
        BarCmd::OpenClip,
        BarCmd::OpenFolder,
        BarCmd::OpenClip,
        BarCmd::Close,
    ];
    assert_eq!(commands(&sheet), all);
    let say = sheet.parts.iter().find_map(|p| match &p.what {
        What::Say { title, note } => Some((title.as_str(), note.as_str())),
        _ => None,
    });
    let note = format!("{} · MP4", format_elapsed(12_400));
    assert_eq!(say, Some(("Clip saved", note.as_str())));
}

#[test]
fn saved_bar_says_what_to_do_when_the_clip_is_not_there() {
    let sheet = bar(&failed_view(), &measure);
    assert_eq!(commands(&sheet), [BarCmd::Close]);
    let part = &sheet.parts[1];
    assert!(matches!(&part.what, What::Say { note, .. } if note.contains("Choose another")));
    assert!(part.name.contains("0x80070003"), "the reason is its name");
}
