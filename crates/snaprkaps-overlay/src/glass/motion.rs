//! A number that moves to its newest target. With Windows animations off it is there at once.

use std::time::{Duration, Instant};

use snaprkaps_core::glass::spring;

#[derive(Clone, Copy, Debug)]
pub struct Tween {
    from: f32,
    to: f32,
    since: Option<Instant>,
    span: Duration,
    springy: bool,
}

impl Tween {
    /// At rest on `value`; slows down towards a target, which takes `ms`.
    pub fn ease(value: f32, ms: u64) -> Self {
        Self {
            from: value,
            to: value,
            since: None,
            span: Duration::from_millis(ms),
            springy: false,
        }
    }

    /// The same, but runs a little past the target and settles back.
    pub fn spring(value: f32, ms: u64) -> Self {
        Self {
            springy: true,
            ..Self::ease(value, ms)
        }
    }

    pub fn target(&self) -> f32 {
        self.to
    }

    /// Stands on `value` with no movement.
    pub fn jump(&mut self, value: f32) {
        (self.from, self.to, self.since) = (value, value, None);
    }

    /// Heads for `to` from wherever the value is now.
    pub fn go(&mut self, to: f32, now: Instant, animate: bool) {
        if !animate {
            self.jump(to);
        } else if (to - self.to).abs() > f32::EPSILON {
            (self.from, self.to, self.since) = (self.value(now), to, Some(now));
        }
    }

    pub fn value(&self, now: Instant) -> f32 {
        let Some(since) = self.since.filter(|_| self.running(now)) else {
            return self.to;
        };
        let t = now.saturating_duration_since(since).as_secs_f32() / self.span.as_secs_f32();
        let t = if self.springy {
            spring(t)
        } else {
            1.0 - (1.0 - t).powi(3)
        };
        self.from + (self.to - self.from) * t
    }

    pub fn running(&self, now: Instant) -> bool {
        self.since
            .is_some_and(|s| now.saturating_duration_since(s) < self.span)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_motion_turns_around_without_a_jump_and_ends_on_time() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        for mut v in [Tween::ease(0.6, 120), Tween::spring(0.6, 120)] {
            assert!(!v.running(t0));
            v.go(1.0, t0, true);
            assert_eq!(v.value(t0), 0.6);
            let mid = v.value(t0 + ms(30));
            assert!(mid > 0.6, "{mid}");
            v.go(0.6, t0 + ms(30), true);
            assert!((v.value(t0 + ms(30)) - mid).abs() < 1e-5);
            assert!(v.running(t0 + ms(149)) && !v.running(t0 + ms(150)));
            assert_eq!(v.value(t0 + ms(150)), 0.6);
        }
    }

    #[test]
    fn glass_motion_is_instant_when_animations_are_off() {
        let t0 = Instant::now();
        let mut v = Tween::spring(0.0, 500);
        v.go(1.0, t0, false);
        assert_eq!(v.value(t0), 1.0);
        assert!(!v.running(t0));
    }

    #[test]
    fn glass_motion_spring_passes_its_target_a_little() {
        let t0 = Instant::now();
        let mut v = Tween::spring(0.0, 500);
        v.go(100.0, t0, true);
        let top = (0..500)
            .map(|i| v.value(t0 + Duration::from_millis(i)))
            .fold(0.0, f32::max);
        assert!((114.0..118.0).contains(&top), "{top}");
    }
}
