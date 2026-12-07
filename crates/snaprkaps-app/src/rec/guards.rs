//! Safety limits around a recording: free disk space, GIF length, and the two-click Trash.

use std::time::{Duration, Instant};

use snaprkaps_record::{free_disk_bytes, must_stop_recording, too_little_to_start, RecordFormat};

use super::bar_layout::live_row::GIF_MAX_MS;
use super::bar_layout::BarPhase;
use super::{Action, RecordController};

/// How often free space is checked while recording.
const DISK_CHECK_EVERY: Duration = Duration::from_secs(5);
/// How long an armed Trash waits for the confirming click.
const TRASH_CONFIRM: Duration = Duration::from_secs(3);

/// True once a GIF has reached its length limit.
pub(super) fn gif_at_limit(format: RecordFormat, elapsed_ms: u64) -> bool {
    format == RecordFormat::Gif && elapsed_ms >= GIF_MAX_MS
}

impl RecordController {
    /// Re-reads free space for the recordings folder; true if there is too little to start.
    pub(super) fn refresh_low_disk(&mut self) -> bool {
        self.view.low_disk = too_little_to_start(free_disk_bytes(&self.output_dir));
        self.view.low_disk
    }

    /// Runs on every timer tick while recording: stops and saves a GIF at its length limit or
    /// when the disk is nearly full, and disarms Trash after its confirm window.
    pub(super) fn live_guards(&mut self) {
        if self.view.phase != BarPhase::Recording {
            return;
        }
        if self
            .trash_armed_at
            .is_some_and(|t| t.elapsed() >= TRASH_CONFIRM)
        {
            self.trash_armed_at = None;
            self.view.trash_armed = false;
        }
        if gif_at_limit(self.view.format, self.view.elapsed_ms) {
            self.stop();
            return;
        }
        if self.last_disk_check.elapsed() >= DISK_CHECK_EVERY {
            self.last_disk_check = Instant::now();
            if must_stop_recording(free_disk_bytes(&self.output_dir)) {
                self.stop();
            }
        }
    }

    /// First click arms Trash; a second click within the confirm window discards the clip.
    pub(super) fn on_discard(&mut self) -> Action {
        if self.view.phase != BarPhase::Recording {
            return Action::None;
        }
        if self.trash_armed_at.is_some() {
            self.cancel();
            return Action::Cancelled;
        }
        self.trash_armed_at = Some(Instant::now());
        self.view.trash_armed = true;
        self.bar_win.update(self.view.clone());
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_gifs_have_a_length_limit() {
        assert!(!gif_at_limit(RecordFormat::Gif, GIF_MAX_MS - 1));
        assert!(gif_at_limit(RecordFormat::Gif, GIF_MAX_MS));
        assert!(!gif_at_limit(RecordFormat::Mp4, GIF_MAX_MS * 10));
    }
}
