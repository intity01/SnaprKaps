//! The bar after a recording: it tells that the clip is saved, or why not, where the recording
//! was stopped.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use snaprkaps_record::RecordOutput;

use super::bar_cmd::{BarCmd, BarPhase, Done};
use super::bar_win::{RecBarWin, CMD_TICK};
use super::RecordController;

/// How long the news of a saved clip stays while the pointer is not on it.
const STAY: Duration = Duration::from_secs(8);
/// Longest error text shown on the bar; the log has all of it.
const DETAIL_CHARS: usize = 120;

/// What a click on the bar asks of the app. The bar is done in every case but `Stay`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Stay,
    Close,
    OpenFolder,
    OpenClip,
}

/// Counts the time without the pointer.
struct Clock {
    /// `None` = stays until it is closed.
    left: Option<Duration>,
    last: Instant,
}

impl Clock {
    /// Returns true when the time is up.
    fn tick(&mut self, pointed: bool, now: Instant) -> bool {
        let passed = now.saturating_duration_since(self.last);
        self.last = now;
        let Some(left) = &mut self.left else {
            return false;
        };
        if !pointed {
            *left = left.saturating_sub(passed);
        }
        left.is_zero()
    }
}

pub struct SavedBar {
    bar: RecBarWin,
    /// The saved file.
    pub clip: Option<PathBuf>,
    clock: Clock,
}

impl SavedBar {
    /// Turns the recording's bar into the news of a saved clip.
    pub fn saved(ctrl: RecordController, out: &RecordOutput, picture_opens: bool) -> Self {
        let done = Done::Saved {
            length_ms: out.duration_ms,
            picture_opens,
        };
        let mut this = Self::new(ctrl, done, Some(STAY));
        this.bar.set_picture(&out.thumbnail);
        this.clip = Some(out.path.clone());
        this
    }

    /// Turns the recording's bar into an error: what to do next, and what went wrong.
    pub fn failed(ctrl: RecordController, next_step: &str, detail: &str) -> Self {
        let done = Done::Failed {
            next_step: next_step.into(),
            detail: cut(detail),
        };
        Self::new(ctrl, done, None)
    }

    fn new(mut ctrl: RecordController, done: Done, left: Option<Duration>) -> Self {
        ctrl.ink_win.hide();
        ctrl.frame_win.hide();
        (ctrl.view.phase, ctrl.view.done) = (BarPhase::Done, Some(done));
        ctrl.bar_win.update(ctrl.view);
        Self {
            bar: ctrl.bar_win,
            clip: None,
            clock: Clock {
                left,
                last: Instant::now(),
            },
        }
    }

    pub fn handle_raw_cmd(&mut self, raw: usize) -> After {
        if raw == CMD_TICK {
            let pointed = self.bar.contains_cursor();
            let up = self.clock.tick(pointed, Instant::now());
            return if up { After::Close } else { After::Stay };
        }
        match BarCmd::decode(raw) {
            Some(BarCmd::OpenFolder) => After::OpenFolder,
            Some(BarCmd::OpenClip) => After::OpenClip,
            Some(BarCmd::Close) => After::Close,
            _ => After::Stay,
        }
    }
}

/// One line of at most [`DETAIL_CHARS`] characters.
fn cut(detail: &str) -> String {
    let line = detail.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= DETAIL_CHARS {
        return line;
    }
    let short: String = line.chars().take(DETAIL_CHARS - 1).collect();
    format!("{}…", short.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_bar_goes_after_eight_seconds_without_the_pointer() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut clock = Clock {
            left: Some(STAY),
            last: t0,
        };
        assert!(!clock.tick(false, at(7)));
        // Ten seconds with the pointer on it do not count.
        assert!(!clock.tick(true, at(17)));
        assert!(!clock.tick(false, at(17)));
        assert!(clock.tick(false, at(18)));
    }

    #[test]
    fn saved_bar_stays_when_saving_failed() {
        let t0 = Instant::now();
        let mut clock = Clock {
            left: None,
            last: t0,
        };
        assert!(!clock.tick(false, t0 + Duration::from_secs(3600)));
    }

    #[test]
    fn saved_bar_cuts_a_long_error_to_one_line() {
        assert_eq!(cut("disk\r\nfull"), "disk full");
        let long = cut(&"word ".repeat(80));
        assert!(long.chars().count() <= DETAIL_CHARS && long.ends_with('…'));
    }
}
