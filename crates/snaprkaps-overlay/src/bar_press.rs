//! The press of a Mode Bar button: it sinks a little while held and springs back on release,
//! so a click is felt. Pure timing.

use std::time::{Duration, Instant};

/// How small a held button gets.
pub const PRESSED_SCALE: f32 = 0.93;
/// Time to sink when pressed.
const SINK: Duration = Duration::from_millis(40);
/// Time for the spring back to settle.
const SPRING: Duration = Duration::from_millis(180);

/// Which button is held or springing back, and since when.
#[derive(Clone, Copy, Debug, Default)]
pub struct Press {
    down: Option<(usize, Instant)>,
    /// Released button, release time, and the scale it had sunk to.
    up: Option<(usize, Instant, f32)>,
}

/// Scale while held: eases from 1 down to [`PRESSED_SCALE`] over [`SINK`].
pub fn sink_scale(since: Instant, now: Instant) -> f32 {
    let t = (now.saturating_duration_since(since).as_secs_f32() / SINK.as_secs_f32()).min(1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    1.0 - (1.0 - PRESSED_SCALE) * eased
}

/// Scale after release: a damped spring from `from` back to 1, with a small overshoot.
pub fn spring_scale(from: f32, since: Instant, now: Instant) -> f32 {
    let t = now.saturating_duration_since(since).as_secs_f32();
    if t >= SPRING.as_secs_f32() {
        return 1.0;
    }
    let decay = (-t / 0.035).exp();
    let wave = (t * std::f32::consts::TAU / 0.12).cos();
    1.0 - (1.0 - from) * decay * wave
}

impl Press {
    pub fn advance(&mut self, pressed: bool, pointed: Option<usize>, now: Instant) {
        match (self.down, pressed) {
            (None, true) => {
                if let Some(i) = pointed {
                    self.down = Some((i, now));
                    self.up = None;
                }
            }
            (Some((i, since)), false) => {
                self.down = None;
                // Spring from wherever the sink had got to.
                self.up = Some((i, now, sink_scale(since, now)));
            }
            _ => {}
        }
    }

    pub fn running(&self, now: Instant, animate: bool) -> bool {
        animate
            && (self
                .down
                .is_some_and(|(_, s)| now.saturating_duration_since(s) < SINK)
                || self
                    .up
                    .is_some_and(|(_, s, _)| now.saturating_duration_since(s) < SPRING))
    }

    /// How large to draw button `i`.
    pub fn scale(&self, i: usize, now: Instant, animate: bool) -> f32 {
        match (self.down, self.up) {
            _ if !animate => 1.0,
            (Some((d, since)), _) if d == i => sink_scale(since, now),
            (_, Some((u, since, from))) if u == i => spring_scale(from, since, now),
            _ => 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sinks_while_held_then_springs_past_one_and_settles() {
        let t0 = Instant::now();
        assert_eq!(sink_scale(t0, t0), 1.0);
        assert!((sink_scale(t0, t0 + SINK) - PRESSED_SCALE).abs() < 1e-5);
        assert_eq!(spring_scale(PRESSED_SCALE, t0, t0), PRESSED_SCALE);
        let over = (1..30)
            .map(|ms| spring_scale(PRESSED_SCALE, t0, t0 + Duration::from_millis(ms * 10)))
            .fold(0.0_f32, f32::max);
        assert!(over > 1.0 && over < 1.03, "a small overshoot: {over}");
        assert_eq!(spring_scale(PRESSED_SCALE, t0, t0 + SPRING), 1.0);
    }

    #[test]
    fn release_springs_back_and_stops_running() {
        let t0 = Instant::now();
        let mut p = Press::default();
        p.advance(true, Some(2), t0);
        assert!(p.running(t0, true));
        assert!((p.scale(2, t0 + SINK, true) - PRESSED_SCALE).abs() < 1e-5);
        assert_eq!(p.scale(1, t0 + SINK, true), 1.0);
        assert_eq!(p.scale(2, t0 + SINK, false), 1.0);
        let up = t0 + SINK * 2;
        p.advance(false, None, up);
        assert!(p.running(up, true));
        assert!(!p.running(up + SPRING, true));
        assert_eq!(p.scale(2, up + SPRING, true), 1.0);
        assert!(!p.running(up, false), "no motion when animation is off");
    }
}
