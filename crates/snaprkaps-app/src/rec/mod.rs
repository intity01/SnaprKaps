//! Screen-recording overlay coordinator: setup bar, border frame, live ink canvas, and worker.

mod bar_cmd;
pub mod bar_draw;
mod bar_gdi;
mod bar_icons;
pub mod bar_layout;
mod bar_meter;
mod bar_tip;
mod bar_win;
mod controller_cmd;
mod countdown;
mod countdown_win;
pub use countdown_win::set_countdown_seconds;
mod device_pick;
mod frame_geom;
mod frame_paint;
mod frame_win;
mod guards;
mod ink_win;
mod layered;
mod palette;
pub mod picks;
mod win_util;

pub use win_util::window_rect;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use snaprkaps_core::Rect;
use snaprkaps_record::{
    list_audio_devices, AudioConfig, AudioDevice, AudioDeviceSelection, InkBoard, InkTool,
    RecordConfig, RecordFormat, RecordOutput, RecordSize, RecordTarget, Recorder,
};
use windows::Win32::Foundation::HWND;

use bar_layout::{dock_bar, layout_bar, BarPhase, BarViewState};
use bar_win::RecBarWin;
use frame_win::RecFrameWin;
use ink_win::RecInkWin;
use win_util::{format_target_label, monitor_rect_for, monitor_work_and_dpi, window_display_name};

use palette::{FRAME_PAUSED, FRAME_RECORDING, FRAME_SETUP};

pub enum Action {
    None,
    Cancelled,
    Reselect,
}

pub struct SetupParams {
    pub owner: HWND,
    pub cmd_msg: u32,
    pub target: RecordTarget,
    pub rect: Rect,
    pub output_dir: PathBuf,
    pub format: RecordFormat,
    pub fps: u32,
    /// Rate last picked for the other format, restored when the bar switches to it.
    pub other_fps: u32,
    pub size: RecordSize,
    pub audio: AudioConfig,
    pub audio_devices: AudioDeviceSelection,
    pub thai: bool,
    pub monitor_idx: usize,
    pub monitor_count: usize,
}

pub struct RecordController {
    target: RecordTarget,
    output_dir: PathBuf,
    audio_devices: AudioDeviceSelection,
    menu_devices: Vec<AudioDevice>,
    view: BarViewState,
    t0: Instant,
    ink: Arc<Mutex<InkBoard>>,
    recorder: Option<Recorder>,
    frame_win: RecFrameWin,
    ink_win: RecInkWin,
    bar_win: RecBarWin,
    monitor_idx: usize,
    monitor_count: usize,
    window_name: Option<String>,
    window_hidden: bool,
    owner: HWND,
    cmd_msg: u32,
    countdown_win: Option<countdown_win::CountdownWin>,
    countdown_t0: Option<Instant>,
    last_disk_check: Instant,
    trash_armed_at: Option<Instant>,
    other_fps: u32,
}

impl RecordController {
    pub fn open_setup(mut p: SetupParams) -> windows_core::Result<Self> {
        let valid_fps = if p.format.fps_options().contains(&p.fps) {
            p.fps
        } else {
            p.format.default_fps()
        };
        let system_device = resolve_device_name(true, &mut p.audio_devices.system_id);
        let mic_device = resolve_device_name(false, &mut p.audio_devices.mic_id);
        let t0 = Instant::now();
        let ink = Arc::new(Mutex::new(InkBoard::new()));
        let monitor_rect = match p.target {
            RecordTarget::Region { monitor_rect, .. } => monitor_rect,
            RecordTarget::Window { .. } => monitor_rect_for(p.rect),
        };
        let window_name = match p.target {
            RecordTarget::Window { hwnd } => window_display_name(hwnd),
            RecordTarget::Region { .. } => None,
        };
        let target_label = format_target_label(
            p.target,
            p.rect,
            p.thai,
            p.monitor_idx,
            p.monitor_count,
            window_name.as_deref(),
        );
        let interactive = matches!(p.target, RecordTarget::Region { .. });
        let frame_win = RecFrameWin::create(
            p.owner,
            p.cmd_msg,
            p.rect,
            monitor_rect,
            FRAME_SETUP,
            interactive,
        )?;
        let ink_win = RecInkWin::create(p.rect, Arc::clone(&ink), t0)?;
        let view = BarViewState {
            phase: BarPhase::Setup,
            target_label,
            format: p.format,
            fps: valid_fps,
            size: p.size,
            audio: p.audio,
            system_device,
            mic_device,
            mic_muted: false,
            mic_level_milli: 0,
            elapsed_ms: 0,
            paused: false,
            draw_on: false,
            tool: InkTool::Pen,
            color_idx: 0,
            thai: p.thai,
            hover_idx: None,
            device_menu: None,
            countdown: 0,
            system_level_milli: 0,
            low_disk: false,
            trash_armed: false,
        };
        let (work, dpi) = monitor_work_and_dpi(p.rect);
        let layout = layout_bar(&view, dpi);
        let (bx, by) = dock_bar(
            p.rect,
            work,
            layout.width,
            layout.height,
            (14 * dpi as i32) / 96,
        );
        let bar_win = RecBarWin::create(p.owner, p.cmd_msg, bx, by, dpi, view.clone())?;
        let mut ctrl = Self {
            target: p.target,
            output_dir: p.output_dir,
            audio_devices: p.audio_devices,
            menu_devices: Vec::new(),
            view,
            t0,
            ink,
            recorder: None,
            frame_win,
            ink_win,
            bar_win,
            monitor_idx: p.monitor_idx,
            monitor_count: p.monitor_count,
            window_name,
            window_hidden: false,
            owner: p.owner,
            cmd_msg: p.cmd_msg,
            countdown_win: None,
            countdown_t0: None,
            last_disk_check: Instant::now(),
            trash_armed_at: None,
            other_fps: p.other_fps,
        };
        // Forget an Esc pressed before setup opened (e.g. in the region picker).
        let _ = countdown::key_hit(windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE.0);
        if ctrl.refresh_low_disk() {
            ctrl.bar_win.update(ctrl.view.clone());
        }
        Ok(ctrl)
    }

    pub fn is_recording(&self) -> bool {
        self.view.phase == BarPhase::Recording
    }

    pub fn current_format(&self) -> RecordFormat {
        self.view.format
    }

    /// Rates picked for MP4 and for GIF.
    pub fn current_fps_pair(&self) -> (u32, u32) {
        match self.view.format {
            RecordFormat::Mp4 => (self.view.fps, self.other_fps),
            RecordFormat::Gif => (self.other_fps, self.view.fps),
        }
    }

    pub fn current_size(&self) -> RecordSize {
        self.view.size
    }

    pub fn current_audio(&self) -> AudioConfig {
        self.view.audio
    }

    pub fn current_audio_devices(&self) -> AudioDeviceSelection {
        self.audio_devices.clone()
    }

    pub fn start(&mut self, on_done: impl FnOnce(Result<RecordOutput, String>) + Send + 'static) {
        if self.view.phase != BarPhase::Setup {
            return;
        }
        self.frame_win.set_interactive(false, FRAME_RECORDING);
        let cfg = RecordConfig {
            format: self.view.format,
            fps: self.view.fps,
            output_dir: self.output_dir.clone(),
            target: self.target,
            audio: if self.view.format == RecordFormat::Mp4 {
                self.view.audio
            } else {
                AudioConfig::default()
            },
            audio_devices: self.audio_devices.clone(),
            size: self.view.size,
        };
        self.view.phase = BarPhase::Recording;
        self.view.paused = false;
        self.view.mic_muted = false;
        self.view.mic_level_milli = 0;
        self.view.system_level_milli = 0;
        self.view.trash_armed = false;
        self.trash_armed_at = None;
        self.last_disk_check = Instant::now();
        self.view.elapsed_ms = 0;
        self.recorder = Some(Recorder::start(
            cfg,
            Arc::clone(&self.ink),
            self.t0,
            on_done,
        ));
        self.bar_win.update(self.view.clone());
    }

    pub fn stop(&mut self) {
        if self.view.phase != BarPhase::Recording {
            return;
        }
        self.view.phase = BarPhase::Saving;
        self.view.draw_on = false;
        self.ink_win.set_draw_mode(false);
        self.ink_win.hide();
        self.frame_win.hide();
        self.bar_win.update(self.view.clone());
        if let Some(rec) = &self.recorder {
            rec.stop();
        }
    }

    pub fn cancel(&mut self) {
        self.countdown_win = None;
        self.countdown_t0 = None;
        self.ink_win.hide();
        self.frame_win.hide();
        self.bar_win.hide();
        if let Some(mut rec) = self.recorder.take() {
            rec.cancel();
        }
    }
}

fn resolve_device_name(loopback: bool, id: &mut Option<String>) -> Option<String> {
    let target = id.as_deref()?;
    let found = list_audio_devices(loopback)
        .into_iter()
        .find(|d| d.id == target)
        .map(|d| d.name);
    if found.is_none() {
        *id = None;
    }
    found
}
