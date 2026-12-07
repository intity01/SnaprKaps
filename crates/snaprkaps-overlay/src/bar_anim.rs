//! The bar's short fades. Pure timing; drawing lives in `render.rs`.
//!
//! The first frame after the overlay appears is always drawn at its final look: nothing here
//! delays the bar (`R12`).

use std::time::{Duration, Instant};

pub const FADE: Duration = Duration::from_millis(120);
/// Opacity of an idle bar when the "fade until hovered" option is on.
pub const IDLE_OPACITY: f32 = 0.6;

/// Ease-out progress from 0 to 1 over [`FADE`]; always 1 when animation is off.
pub fn progress(since: Instant, now: Instant, animate: bool) -> f32 {
    crate::sel_anim::ease_out(since, FADE, now, animate)
}

/// How long the pointer rests on a button before its name shows.
pub const TIP_DELAY: Duration = Duration::from_millis(1000);

/// Tooltip opacity: nothing for [`TIP_DELAY`] after the pointer reached the button, then a
/// [`FADE`] in (or at once when animation is off). A click never shows a name.
pub fn tip_alpha(pointed_since: Instant, now: Instant, animate: bool) -> f32 {
    let start = pointed_since + TIP_DELAY;
    if now < start {
        0.0
    } else {
        progress(start, now, animate)
    }
}

/// A value that glides to its newest target.
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    from: f32,
    to: f32,
    since: Instant,
}

impl Tween {
    pub fn settled(value: f32, now: Instant) -> Self {
        Self {
            from: value,
            to: value,
            since: now,
        }
    }

    /// Heads for `to` from wherever the value is now.
    pub fn retarget(&mut self, to: f32, now: Instant, animate: bool) {
        if (to - self.to).abs() > f32::EPSILON {
            self.from = self.value(now, animate);
            self.to = to;
            self.since = now;
        }
    }

    pub fn value(&self, now: Instant, animate: bool) -> f32 {
        self.from + (self.to - self.from) * progress(self.since, now, animate)
    }

    pub fn running(&self, now: Instant, animate: bool) -> bool {
        (self.to - self.from).abs() > f32::EPSILON && progress(self.since, now, animate) < 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fades_end_on_time_and_are_instant_when_off() {
        let t0 = Instant::now();
        assert_eq!(progress(t0, t0, true), 0.0);
        let half = progress(t0, t0 + FADE / 2, true);
        assert!(half > 0.5 && half < 1.0, "ease-out: {half}");
        assert_eq!(progress(t0, t0 + FADE, true), 1.0);
        assert_eq!(progress(t0, t0, false), 1.0);
    }

    #[test]
    fn tooltip_waits_for_a_pause_then_fades_in() {
        let t0 = Instant::now();
        assert_eq!(tip_alpha(t0, t0, true), 0.0);
        assert_eq!(tip_alpha(t0, t0 + TIP_DELAY / 2, false), 0.0);
        let mid = tip_alpha(t0, t0 + TIP_DELAY + FADE / 2, true);
        assert!(mid > 0.0 && mid < 1.0, "{mid}");
        assert_eq!(tip_alpha(t0, t0 + TIP_DELAY + FADE, true), 1.0);
        assert_eq!(tip_alpha(t0, t0 + TIP_DELAY, false), 1.0);
    }

    #[test]
    fn tween_starts_settled_and_turns_around_without_a_jump() {
        let t0 = Instant::now();
        let mut a = Tween::settled(IDLE_OPACITY, t0);
        assert!(!a.running(t0, true));
        a.retarget(1.0, t0, true);
        assert!(a.running(t0 + FADE / 4, true));
        let mid = a.value(t0 + FADE / 4, true);
        a.retarget(IDLE_OPACITY, t0 + FADE / 4, true);
        assert!((a.value(t0 + FADE / 4, true) - mid).abs() < 1e-5);
        assert_eq!(a.value(t0 + FADE * 2, true), IDLE_OPACITY);
        assert!(!a.running(t0 + FADE * 2, true));
        a.retarget(1.0, t0, false);
        assert_eq!(a.value(t0, false), 1.0);
    }
}
