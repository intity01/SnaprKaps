//! When a button's name shows, and how faint an idle bar gets. Pure timing.

use std::time::{Duration, Instant};

use snaprkaps_core::glass::TIP_FADE_MS;

/// Opacity of an idle bar when the "fade until hovered" option is on.
pub const IDLE_OPACITY: f32 = 0.6;

/// How long the pointer rests on a button before its name shows.
pub const TIP_DELAY: Duration = Duration::from_millis(1000);

/// Tooltip opacity: nothing for [`TIP_DELAY`] after the pointer reached the button, then a short
/// fade in (or at once when animation is off). A click never shows a name.
pub fn tip_alpha(pointed_since: Instant, now: Instant, animate: bool) -> f32 {
    let start = pointed_since + TIP_DELAY;
    if now < start {
        0.0
    } else {
        crate::sel_anim::ease_out(start, Duration::from_millis(TIP_FADE_MS), now, animate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_waits_for_a_pause_then_fades_in() {
        let fade = Duration::from_millis(TIP_FADE_MS);
        let t0 = Instant::now();
        assert_eq!(tip_alpha(t0, t0, true), 0.0);
        assert_eq!(tip_alpha(t0, t0 + TIP_DELAY / 2, false), 0.0);
        let mid = tip_alpha(t0, t0 + TIP_DELAY + fade / 2, true);
        assert!(mid > 0.0 && mid < 1.0, "{mid}");
        assert_eq!(tip_alpha(t0, t0 + TIP_DELAY + fade, true), 1.0);
        assert_eq!(tip_alpha(t0, t0 + TIP_DELAY, false), 1.0);
    }
}
