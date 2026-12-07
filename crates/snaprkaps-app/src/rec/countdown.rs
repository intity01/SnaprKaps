//! The 3-2-1 between pressing Record and the recorder starting.

use std::time::Instant;

use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_RETURN};

use super::bar_layout::BarPhase;
use super::countdown_win::{countdown_digit, CountdownWin};
use super::win_util::monitor_work_and_dpi;
use super::RecordController;

/// What a timer tick means for a running countdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CountdownStep {
    None,
    Go,
}

/// True if `vk` went down since the last call or is down now.
pub(super) fn key_hit(vk: u16) -> bool {
    // SAFETY: reads global key state; no pointers involved.
    let state = unsafe { GetAsyncKeyState(i32::from(vk)) };
    (state as u16) & 0x8001 != 0
}

impl RecordController {
    /// Starts the 3-2-1 from setup: shows the badge on the target and the digit on the bar.
    pub(super) fn begin_countdown(&mut self) {
        if self.view.phase != BarPhase::Setup {
            return;
        }
        if self.refresh_low_disk() {
            self.bar_win.update(self.view.clone());
            return;
        }
        let target = self.frame_win.target_rect();
        let (_, dpi) = monitor_work_and_dpi(target);
        // Clear key presses made before the countdown began.
        let _ = (key_hit(VK_ESCAPE.0), key_hit(VK_RETURN.0));
        self.countdown_win = CountdownWin::show(self.owner, self.cmd_msg, target, dpi);
        self.countdown_t0 = Some(Instant::now());
        self.view.phase = BarPhase::Countdown;
        self.view.countdown = 3;
        self.bar_win.update(self.view.clone());
    }

    /// Back to setup without recording.
    pub(super) fn abort_countdown(&mut self) {
        self.countdown_win = None;
        self.countdown_t0 = None;
        if self.view.phase == BarPhase::Countdown {
            self.view.phase = BarPhase::Setup;
            self.bar_win.update(self.view.clone());
        }
    }

    /// Ends the countdown so recording can start now.
    pub(super) fn finish_countdown(&mut self) {
        self.countdown_win = None;
        self.countdown_t0 = None;
        if self.view.phase == BarPhase::Countdown {
            self.view.phase = BarPhase::Setup;
        }
    }

    /// Advances the digit; Esc goes back to setup, Enter or the end of the count says go.
    pub(super) fn countdown_tick(&mut self) -> CountdownStep {
        let Some(t0) = self.countdown_t0 else {
            return CountdownStep::None;
        };
        if key_hit(VK_ESCAPE.0) {
            self.abort_countdown();
            return CountdownStep::None;
        }
        if key_hit(VK_RETURN.0) {
            return CountdownStep::Go;
        }
        let elapsed = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);
        match countdown_digit(elapsed) {
            Some(d) => {
                if d != self.view.countdown {
                    self.view.countdown = d;
                    self.bar_win.update(self.view.clone());
                }
                if let Some(w) = &self.countdown_win {
                    w.set_digit(d);
                }
                CountdownStep::None
            }
            None => CountdownStep::Go,
        }
    }
}
