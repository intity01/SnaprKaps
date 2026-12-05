//! Command dispatch and timer tick handling for `RecordController`.

use snaprkaps_record::{
    list_audio_devices, next_device_id, RecordFormat, RecordOutput, RecordTarget,
};

use super::bar_layout::{BarCmd, BarPhase};
use super::bar_win::{CMD_FRAME_CHANGED, CMD_TICK};
use super::win_util::{format_target_label, is_window_minimized, monitor_rect_for, window_rect};
use super::{Action, RecordController, COLOR_AMBER_BGR, COLOR_CRIMSON_BGR, COLOR_YELLOW_BGR};

impl RecordController {
    pub fn handle_raw_cmd(
        &mut self,
        raw: usize,
        on_done: impl FnOnce(Result<RecordOutput, String>) + Send + 'static,
    ) -> Action {
        if raw == CMD_TICK {
            self.on_tick();
            return Action::None;
        }
        if raw == CMD_FRAME_CHANGED && self.view.phase == BarPhase::Setup {
            let rect = self.frame_win.target_rect();
            if let RecordTarget::Region {
                rect: ref mut r, ..
            } = self.target
            {
                *r = rect;
            }
            self.ink_win.set_rect(rect);
            self.view.target_label = format_target_label(
                self.target,
                rect,
                self.view.thai,
                self.monitor_idx,
                self.monitor_count,
                self.window_name.as_deref(),
            );
            self.bar_win.update(self.view.clone());
            return Action::None;
        }
        let Some(cmd) = BarCmd::decode(raw) else {
            return Action::None;
        };
        match cmd {
            BarCmd::SelectFormat(fmt) if self.view.phase == BarPhase::Setup => {
                self.view.format = fmt;
                if !fmt.fps_options().contains(&self.view.fps) {
                    self.view.fps = fmt.default_fps();
                }
            }
            BarCmd::SelectFps(fps) if self.view.phase == BarPhase::Setup => {
                if self.view.format.fps_options().contains(&fps) {
                    self.view.fps = fps;
                }
            }
            BarCmd::ToggleSystemAudio
                if self.view.phase == BarPhase::Setup && self.view.format == RecordFormat::Mp4 =>
            {
                self.view.audio.system = !self.view.audio.system;
            }
            BarCmd::ToggleMicAudio
                if self.view.phase == BarPhase::Setup && self.view.format == RecordFormat::Mp4 =>
            {
                self.view.audio.mic = !self.view.audio.mic;
            }
            BarCmd::CycleSystemDevice
                if self.view.phase == BarPhase::Setup && self.view.format == RecordFormat::Mp4 =>
            {
                let (id, name) = cycle_device(true, self.audio_devices.system_id.as_deref());
                self.audio_devices.system_id = id;
                self.view.system_device = name;
            }
            BarCmd::CycleMicDevice
                if self.view.phase == BarPhase::Setup && self.view.format == RecordFormat::Mp4 =>
            {
                let (id, name) = cycle_device(false, self.audio_devices.mic_id.as_deref());
                self.audio_devices.mic_id = id;
                self.view.mic_device = name;
            }
            BarCmd::Reselect if self.view.phase == BarPhase::Setup => {
                self.cancel();
                return Action::Reselect;
            }
            BarCmd::Start => {
                self.start(on_done);
                return Action::None;
            }
            BarCmd::Cancel => {
                self.cancel();
                return Action::Cancelled;
            }
            BarCmd::ToggleDraw if self.view.phase == BarPhase::Recording => {
                self.view.draw_on = !self.view.draw_on;
                self.ink_win.set_draw_mode(self.view.draw_on);
            }
            BarCmd::TogglePause if self.view.phase == BarPhase::Recording => self.toggle_pause(),
            BarCmd::ToggleMicMute
                if self.view.phase == BarPhase::Recording
                    && self.view.format == RecordFormat::Mp4
                    && self.view.audio.mic =>
            {
                self.view.mic_muted = !self.view.mic_muted;
                if self.view.mic_muted {
                    self.view.mic_level_milli = 0;
                }
                if let Some(rec) = &self.recorder {
                    rec.set_mic_muted(self.view.mic_muted);
                }
            }
            BarCmd::Stop => {
                self.stop();
                return Action::None;
            }
            BarCmd::SelectTool(tool) => {
                self.view.tool = tool;
                self.ink_win.set_tool(tool);
            }
            BarCmd::SelectColor(idx) => {
                self.view.color_idx = idx;
                self.ink_win.set_color(idx);
            }
            BarCmd::Undo => {
                if self.ink.lock().is_ok_and(|mut b| b.undo()) {
                    self.ink_win.repaint();
                }
                return Action::None;
            }
            BarCmd::Clear => {
                if self.ink.lock().is_ok_and(|mut b| b.clear()) {
                    self.ink_win.repaint();
                }
                return Action::None;
            }
            _ => return Action::None,
        }
        self.bar_win.update(self.view.clone());
        Action::None
    }

    fn toggle_pause(&mut self) {
        self.view.paused = !self.view.paused;
        if let Some(rec) = &self.recorder {
            rec.set_paused(self.view.paused);
        }
        let col = if self.view.paused {
            COLOR_AMBER_BGR
        } else {
            COLOR_CRIMSON_BGR
        };
        let r = self.frame_win.target_rect();
        self.frame_win.redraw(r, col);
    }

    fn on_tick(&mut self) {
        if let Some(rec) = &self.recorder {
            let stats = rec.stats();
            self.view.elapsed_ms = stats.elapsed_ms;
            self.view.paused = stats.paused;
            self.view.mic_muted = stats.mic_muted;
            self.view.mic_level_milli = stats.mic_level_milli;
        }
        if let RecordTarget::Window { hwnd } = self.target {
            if is_window_minimized(hwnd) {
                if !self.window_hidden {
                    self.frame_win.hide();
                    self.ink_win.hide();
                    self.window_hidden = true;
                }
            } else if let Some(rect) = window_rect(hwnd) {
                if self.window_hidden {
                    self.frame_win.show();
                    self.ink_win.show();
                    self.window_hidden = false;
                }
                if rect != self.frame_win.target_rect() {
                    let col = match self.view.phase {
                        BarPhase::Recording if !self.view.paused => COLOR_CRIMSON_BGR,
                        BarPhase::Recording => COLOR_AMBER_BGR,
                        _ => COLOR_YELLOW_BGR,
                    };
                    self.frame_win.update(rect, monitor_rect_for(rect), col);
                    self.ink_win.set_rect(rect);
                }
            }
        }
        if self.view.phase == BarPhase::Recording {
            self.bar_win.update(self.view.clone());
        }
    }
}

fn cycle_device(loopback: bool, current: Option<&str>) -> (Option<String>, Option<String>) {
    let devs = list_audio_devices(loopback);
    let next_id = next_device_id(&devs, current);
    let name = next_id
        .as_deref()
        .and_then(|id| devs.iter().find(|d| d.id == id))
        .map(|d| d.name.clone());
    (next_id, name)
}
