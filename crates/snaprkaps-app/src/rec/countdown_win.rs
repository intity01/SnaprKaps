//! The big number in the middle of the area while the countdown runs. The mouse goes through
//! it and no capture holds it; "Start now" is on the bar.

use std::sync::atomic::{AtomicU32, Ordering};

use snaprkaps_core::Rect;
use snaprkaps_overlay::glass::Area;
use snaprkaps_overlay::live::{Pane, Stage};
use windows_core::Result;

use super::plate::even;
use super::win::Win;

/// Countdown length in seconds (Settings > Record > Countdown: 0 = off, 3 or 5).
static COUNTDOWN_S: AtomicU32 = AtomicU32::new(3);
/// Box of the number with its shadow, in logical pixels.
const SIDE: f32 = 260.0;

/// Sets the countdown length for the next recordings.
pub fn set_countdown_seconds(s: u32) {
    COUNTDOWN_S.store(s.min(9), Ordering::Relaxed);
}

/// The countdown length in seconds.
pub fn countdown_seconds() -> u32 {
    COUNTDOWN_S.load(Ordering::Relaxed)
}

/// The digit to show `elapsed_ms` into the countdown, or `None` once it has run out.
pub fn countdown_digit(elapsed_ms: u64) -> Option<u32> {
    digit_for(u64::from(countdown_seconds()) * 1000, elapsed_ms)
}

fn digit_for(total_ms: u64, elapsed_ms: u64) -> Option<u32> {
    (elapsed_ms < total_ms).then(|| ((total_ms - elapsed_ms).div_ceil(1000)) as u32)
}

/// Pixels per logical pixel for the number: the screen's scaling, less in a small area.
fn size_in(target: Rect, scale: f32) -> f32 {
    let room = target.width().min(target.height()).max(48) as f32;
    scale.min(room * 1.2 / SIDE)
}

pub struct Digit {
    pane: Pane,
    win: Win,
    scale: f32,
    shown: Option<u32>,
}

impl Digit {
    pub fn new(stage: &Stage, target: Rect, scale: f32) -> Result<Self> {
        let scale = size_in(target, scale);
        let side = even(SIDE * scale);
        let (x, y) = (
            target.left + (target.width() - side) / 2,
            target.top + (target.height() - side) / 2,
        );
        let win = Win::new(Rect::from_size(x, y, side, side), true)?;
        let pane = stage.pane(win.0, (side, side), false)?;
        Ok(Self {
            win,
            pane,
            scale,
            shown: None,
        })
    }

    /// Shows `n`; draws only when it is another number.
    pub fn set(&mut self, stage: &Stage, n: u32) -> Result<()> {
        if self.shown == Some(n) {
            return Ok(());
        }
        let picture = stage.digit(&n.to_string(), SIDE, self.scale)?;
        self.pane.draw(stage, self.scale, |p| {
            p.picture(&picture, Area::new(0.0, 0.0, SIDE, SIDE), true);
        })?;
        if self.shown.replace(n).is_none() {
            self.win.show();
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_three_two_one_then_ends() {
        assert_eq!(countdown_digit(0), Some(3));
        assert_eq!(countdown_digit(999), Some(3));
        assert_eq!(countdown_digit(1000), Some(2));
        assert_eq!(countdown_digit(2001), Some(1));
        assert_eq!(countdown_digit(2999), Some(1));
        assert_eq!(countdown_digit(3000), None);
    }

    #[test]
    fn countdown_length_follows_the_setting() {
        assert_eq!(digit_for(5000, 0), Some(5));
        assert_eq!(digit_for(5000, 4999), Some(1));
        assert_eq!(digit_for(0, 0), None, "off starts at once");
    }

    #[test]
    fn rec_bar_steps_countdown_number_fits_a_small_area() {
        assert_eq!(size_in(Rect::from_size(0, 0, 1920, 1080), 1.5), 1.5);
        let small = size_in(Rect::from_size(0, 0, 400, 100), 1.5);
        assert!(150.0 * small < 100.0, "{small}");
    }
}
