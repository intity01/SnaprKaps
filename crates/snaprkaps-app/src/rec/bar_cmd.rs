//! What the recording bar shows and asks for: its state, its commands, and where it docks.

use snaprkaps_core::Rect;
use snaprkaps_record::{AudioConfig, InkTool, RecordFormat, RecordSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarPhase {
    Setup,
    /// The 3-2-1 before recording; the number itself stands on the recorded area.
    Countdown,
    Recording,
    Saving,
    /// The clip is there, or could not be saved; see [`BarViewState::done`].
    Done,
}

/// Every output size, in menu order.
pub const SIZES: [RecordSize; 4] = [
    RecordSize::Auto,
    RecordSize::P1080,
    RecordSize::P720,
    RecordSize::Original,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarCmd {
    SelectFormat(RecordFormat),
    SelectFps(u32),
    /// Opens or closes the list of sizes and frame rates.
    OpenVideoMenu,
    SelectSize(RecordSize),
    ToggleSystemAudio,
    ToggleMicAudio,
    OpenSystemDevices,
    OpenMicDevices,
    /// 0 = Windows default, `i + 1` = the `i`-th listed device.
    PickDevice(usize),
    ToggleMicMute,
    /// Trash on the live pill: first click arms, a second within 3 s discards.
    Discard,
    Reselect,
    Start,
    Cancel,
    ToggleDraw,
    TogglePause,
    Stop,
    SelectTool(InkTool),
    SelectColor(usize),
    Undo,
    Clear,
    /// On the saved bar.
    OpenFolder,
    OpenClip,
    Close,
}

impl BarCmd {
    pub fn encode(self) -> usize {
        match self {
            Self::SelectFormat(RecordFormat::Mp4) => 1,
            Self::SelectFormat(RecordFormat::Gif) => 2,
            Self::SelectFps(fps) => 100 + fps as usize,
            Self::Start => 3,
            Self::Cancel => 4,
            Self::ToggleDraw => 5,
            Self::TogglePause => 6,
            Self::Stop => 7,
            Self::ToggleSystemAudio => 8,
            Self::ToggleMicAudio => 9,
            Self::Reselect => 10,
            Self::OpenSystemDevices => 11,
            Self::OpenMicDevices => 12,
            Self::PickDevice(idx) => 60 + idx.min(MAX_MENU_DEVICES),
            Self::ToggleMicMute => 13,
            Self::Discard => 14,
            Self::OpenVideoMenu => 15,
            Self::SelectSize(size) => 30 + SIZES.iter().position(|s| *s == size).unwrap_or(0),
            Self::SelectTool(InkTool::Pen) => 20,
            Self::SelectTool(InkTool::Arrow) => 21,
            Self::SelectTool(InkTool::Rect) => 22,
            Self::SelectTool(InkTool::Laser) => 23,
            Self::SelectColor(idx) => 40 + idx,
            Self::Undo => 50,
            Self::Clear => 51,
            Self::OpenFolder => 52,
            Self::OpenClip => 53,
            Self::Close => 54,
        }
    }

    pub fn decode(raw: usize) -> Option<Self> {
        match raw {
            1 => Some(Self::SelectFormat(RecordFormat::Mp4)),
            2 => Some(Self::SelectFormat(RecordFormat::Gif)),
            3 => Some(Self::Start),
            4 => Some(Self::Cancel),
            5 => Some(Self::ToggleDraw),
            6 => Some(Self::TogglePause),
            7 => Some(Self::Stop),
            8 => Some(Self::ToggleSystemAudio),
            9 => Some(Self::ToggleMicAudio),
            10 => Some(Self::Reselect),
            11 => Some(Self::OpenSystemDevices),
            12 => Some(Self::OpenMicDevices),
            13 => Some(Self::ToggleMicMute),
            14 => Some(Self::Discard),
            15 => Some(Self::OpenVideoMenu),
            30..=33 => SIZES.get(raw - 30).copied().map(Self::SelectSize),
            20 => Some(Self::SelectTool(InkTool::Pen)),
            21 => Some(Self::SelectTool(InkTool::Arrow)),
            22 => Some(Self::SelectTool(InkTool::Rect)),
            23 => Some(Self::SelectTool(InkTool::Laser)),
            40..=44 => Some(Self::SelectColor(raw - 40)),
            50 => Some(Self::Undo),
            51 => Some(Self::Clear),
            52 => Some(Self::OpenFolder),
            53 => Some(Self::OpenClip),
            54 => Some(Self::Close),
            60..=99 => Some(Self::PickDevice(raw - 60)),
            101..=240 => Some(Self::SelectFps((raw - 100) as u32)),
            _ => None,
        }
    }
}

/// Highest `PickDevice` index the command encoding carries (Default + 39 devices).
pub const MAX_MENU_DEVICES: usize = 39;

/// The open audio-device list of the setup bar: device names in Windows order and the
/// current pick (`None` = Windows default).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceMenu {
    pub loopback: bool,
    pub names: Vec<String>,
    pub selected: Option<usize>,
}

/// The list that is open over the setup bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Menu {
    Video,
    Devices(DeviceMenu),
}

/// How the recording ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    Saved {
        length_ms: u64,
        /// A click on the picture plays the clip; otherwise it shows the clip in its folder.
        picture_opens: bool,
        /// What is wrong with the clip, in a few words.
        trouble: Option<&'static str>,
    },
    /// What to do next, and what Windows said.
    Failed { next_step: String, detail: String },
}

#[derive(Clone, Debug)]
pub struct BarViewState {
    pub phase: BarPhase,
    pub target_label: String,
    /// The target is a window, not a part of a screen.
    pub window: bool,
    pub format: RecordFormat,
    pub fps: u32,
    pub size: RecordSize,
    pub audio: AudioConfig,
    pub system_device: Option<String>,
    pub mic_device: Option<String>,
    pub mic_muted: bool,
    pub mic_level_milli: u16,
    pub elapsed_ms: u64,
    pub paused: bool,
    pub draw_on: bool,
    pub tool: InkTool,
    pub color_idx: usize,
    pub thai: bool,
    pub menu: Option<Menu>,
    pub system_level_milli: u16,
    /// Too little free disk space to start recording.
    pub low_disk: bool,
    /// Trash was clicked once and waits for the confirming click.
    pub trash_armed: bool,
    pub done: Option<Done>,
}

/// Docks the floating pill below `target` (or above it if clipped), clamped inside `work`.
pub fn dock_bar(target: Rect, work: Rect, w: i32, h: i32, gap: i32) -> (i32, i32) {
    let cx = target.left + (target.width() - w) / 2;
    let x = cx.clamp(work.left + gap, (work.right - w - gap).max(work.left));
    let below = target.bottom + gap;
    let y = if below + h <= work.bottom - gap {
        below
    } else if target.top - gap - h >= work.top + gap {
        target.top - gap - h
    } else {
        (work.bottom - h - gap).max(work.top + gap)
    };
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_round_trip() {
        for cmd in [
            BarCmd::SelectFormat(RecordFormat::Mp4),
            BarCmd::SelectFormat(RecordFormat::Gif),
            BarCmd::SelectFps(60),
            BarCmd::OpenVideoMenu,
            BarCmd::SelectSize(RecordSize::Auto),
            BarCmd::SelectSize(RecordSize::Original),
            BarCmd::ToggleSystemAudio,
            BarCmd::ToggleMicAudio,
            BarCmd::OpenSystemDevices,
            BarCmd::OpenMicDevices,
            BarCmd::PickDevice(0),
            BarCmd::PickDevice(7),
            BarCmd::ToggleMicMute,
            BarCmd::Discard,
            BarCmd::Reselect,
            BarCmd::Start,
            BarCmd::Cancel,
            BarCmd::ToggleDraw,
            BarCmd::TogglePause,
            BarCmd::Stop,
            BarCmd::SelectTool(InkTool::Laser),
            BarCmd::SelectColor(3),
            BarCmd::Undo,
            BarCmd::Clear,
            BarCmd::OpenFolder,
            BarCmd::OpenClip,
            BarCmd::Close,
        ] {
            assert_eq!(BarCmd::decode(cmd.encode()), Some(cmd));
        }
    }

    #[test]
    fn dock_bar_prefers_below_and_flips_above_when_near_bottom() {
        let work = Rect::new(0, 0, 1920, 1040);
        let (x, y) = dock_bar(Rect::new(400, 300, 900, 600), work, 300, 40, 12);
        assert_eq!((x, y), (500, 612));
        let (_, y_top) = dock_bar(Rect::new(400, 700, 900, 1020), work, 300, 40, 12);
        assert_eq!(y_top, 648);
    }
}
