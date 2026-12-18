//! The countdown between pressing Record and the recorder starting (length from Settings).

use std::time::Instant;

use snaprkaps_core::Point;
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::bar_layout::BarPhase;
use super::countdown_win::{countdown_digit, countdown_seconds, CountdownWin};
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
    /// True if the pointer is over the bar or the area being recorded. The bar never takes
    /// focus, so Esc and Enter are read machine-wide; this keeps a press meant for another
    /// app (away from the recording) from cancelling or starting a recording.
    pub(super) fn pointer_on_capture(&self) -> bool {
        let mut pt = POINT::default();
        // SAFETY: plain query with a live out-pointer.
        let ok = unsafe { GetCursorPos(&mut pt) }.is_ok();
        let p = Point { x: pt.x, y: pt.y };
        self.bar_win.contains_cursor() || (ok && self.frame_win.target_rect().contains(p))
    }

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
        let secs = countdown_seconds();
        // With the countdown off there is no badge; the next tick starts recording.
        self.countdown_win = (secs > 0)
            .then(|| CountdownWin::show(self.owner, self.cmd_msg, target, dpi))
            .flatten();
        self.countdown_t0 = Some(Instant::now());
        self.view.phase = BarPhase::Countdown;
        self.view.countdown = secs;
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
        // Read both keys every tick so a press away from the recording is not kept for later.
        let (esc, enter) = (key_hit(VK_ESCAPE.0), key_hit(VK_RETURN.0));
        let ours = (esc || enter) && self.pointer_on_capture();
        if esc && ours {
            self.abort_countdown();
            return CountdownStep::None;
        }
        if enter && ours {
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
