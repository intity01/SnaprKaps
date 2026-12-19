//! Frame timings during one pen (or any) press-drag-release, for `SnaprKaps --trace`.

use std::time::{Duration, Instant};

use crate::{ms, Report};

/// Frame times while the primary button is held.
pub struct Stroke {
    frames: u32,
    /// Work per frame, without the time blocked in `Present`.
    max_frame: Duration,
    max_present: Duration,
    max_gap: Duration,
    last: Instant,
}

impl Stroke {
    pub fn new(t0: Instant) -> Self {
        Self {
            frames: 0,
            max_frame: Duration::ZERO,
            max_present: Duration::ZERO,
            max_gap: Duration::ZERO,
            last: t0,
        }
    }

    /// One frame that started at `t0`, ended now, and spent `presenting` in `Present`.
    pub fn frame(&mut self, t0: Instant, presenting: Duration) {
        if self.frames > 0 {
            self.max_gap = self.max_gap.max(t0 - self.last);
        }
        self.frames += 1;
        self.max_frame = self.max_frame.max(t0.elapsed().saturating_sub(presenting));
        self.max_present = self.max_present.max(presenting);
        self.last = t0;
    }

    pub fn report(&self) -> Report {
        Report::Stroke {
            frames: self.frames,
            max_frame_ms: ms(self.max_frame),
            max_present_ms: ms(self.max_present),
            max_gap_ms: ms(self.max_gap),
        }
    }
}

/// Whether the primary button went down and up among `events`.
pub fn primary(events: &[egui::Event]) -> (bool, bool) {
    let mut down = false;
    let mut up = false;
    for e in events {
        if let egui::Event::PointerButton {
            button: egui::PointerButton::Primary,
            pressed,
            ..
        } = e
        {
            if *pressed {
                down = true;
            } else {
                up = true;
            }
        }
    }
    (down, up)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_wait_is_not_counted_as_work() {
        let t0 = Instant::now();
        let mut s = Stroke::new(t0);
        s.frame(t0, Duration::from_secs(3600));
        match s.report() {
            Report::Stroke {
                frames,
                max_frame_ms,
                max_present_ms,
                ..
            } => {
                assert_eq!(frames, 1);
                assert_eq!(max_frame_ms, 0.0);
                assert!(max_present_ms > 1000.0);
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn finds_press_and_release() {
        let ev = |pressed| egui::Event::PointerButton {
            pos: egui::Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        assert_eq!(primary(&[ev(true)]), (true, false));
        assert_eq!(primary(&[ev(true), ev(false)]), (true, true));
        assert_eq!(primary(&[]), (false, false));
    }
}
