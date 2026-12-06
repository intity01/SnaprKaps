//! Pure timing, interruptible rectangle morph math, and badge placement for the selection overlay.

use std::time::{Duration, Instant};

use snaprkaps_core::Rect;
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

pub const MORPH_DUR: Duration = Duration::from_millis(110);
pub const OPEN_DUR: Duration = Duration::from_millis(130);
pub const CLOSE_DUR: Duration = Duration::from_millis(100);
/// Frame 1 starts clearly visible so `bar_in_first_frame` and immediate perception hold.
pub const OPEN_START_ALPHA: f32 = 0.35;
const MAX_TITLE_CHARS: usize = 28;

/// Quadratic ease-out progress from `0.0` to `1.0`; returns `1.0` when animations are off.
pub fn ease_out(since: Instant, dur: Duration, now: Instant, animate: bool) -> f32 {
    if !animate || dur.is_zero() {
        return 1.0;
    }
    let t =
        (now.saturating_duration_since(since).as_secs_f32() / dur.as_secs_f32()).clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl RectF {
    pub fn from_rect(r: Rect) -> Self {
        Self {
            left: r.left as f32,
            top: r.top as f32,
            right: r.right as f32,
            bottom: r.bottom as f32,
        }
    }

    pub fn lerp(self, to: Self, t: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Self {
            left: mix(self.left, to.left),
            top: mix(self.top, to.top),
            right: mix(self.right, to.right),
            bottom: mix(self.bottom, to.bottom),
        }
    }

    pub fn width(self) -> f32 {
        (self.right - self.left).max(0.0)
    }

    pub fn height(self) -> f32 {
        (self.bottom - self.top).max(0.0)
    }
}

/// Interpolates hover highlight bounds across windows smoothly while keeping region drags 1:1.
#[derive(Debug, Default)]
pub struct RectTween {
    active: bool,
    from: RectF,
    to: RectF,
    since: Option<Instant>,
}

impl RectTween {
    pub fn reset(&mut self) {
        self.active = false;
        self.since = None;
    }

    pub fn update(
        &mut self,
        target: Option<Rect>,
        dragging: bool,
        now: Instant,
        animate: bool,
    ) -> Option<RectF> {
        let goal = target.map(RectF::from_rect)?;
        if !self.active || dragging || !animate {
            self.active = true;
            self.from = goal;
            self.to = goal;
            self.since = Some(now);
            return Some(goal);
        }
        if self.to != goal {
            self.from = self.current(now, animate);
            self.to = goal;
            self.since = Some(now);
        }
        Some(self.current(now, animate))
    }

    pub fn running(&self, now: Instant, animate: bool) -> bool {
        self.active
            && self.from != self.to
            && self
                .since
                .is_some_and(|s| ease_out(s, MORPH_DUR, now, animate) < 1.0)
    }

    fn current(&self, now: Instant, animate: bool) -> RectF {
        let t = self
            .since
            .map_or(1.0, |s| ease_out(s, MORPH_DUR, now, animate));
        self.from.lerp(self.to, t)
    }
}

fn format_commas(n: i32) -> String {
    let s = n.max(0).to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

/// Formats `<Title> · 1,920 × 1,080` or `1,280 × 720` when unlabeled.
pub fn format_badge(label: Option<&str>, width: i32, height: i32) -> String {
    let dims = format!("{} × {}", format_commas(width), format_commas(height));
    let Some(raw) = label.map(str::trim).filter(|s| !s.is_empty()) else {
        return dims;
    };
    let title = if raw.chars().count() > MAX_TITLE_CHARS {
        let head: String = raw.chars().take(MAX_TITLE_CHARS - 1).collect();
        format!("{head}…")
    } else {
        raw.to_string()
    };
    format!("{title} · {dims}")
}

/// Places the dimension pill cleanly above the top-left border, tucking inside at top edges.
pub fn place_badge(sel: RectF, pill_w: f32, pill_h: f32, scale: f32, screen: RectF) -> D2D_RECT_F {
    let inset = 8.0 * scale;
    let margin = 4.0 * scale;
    let prefer_top = sel.top - 5.0 * scale - pill_h;
    let fits_above = prefer_top >= screen.top + margin;
    let top = if fits_above {
        prefer_top
    } else {
        sel.top + inset
    };
    let left = if fits_above {
        sel.left + 3.0 * scale
    } else {
        sel.left + inset
    };
    let max_left = (screen.right - margin - pill_w).max(screen.left + margin);
    let max_top = (screen.bottom - margin - pill_h).max(screen.top + margin);
    let l = left.clamp(screen.left + margin, max_left);
    let t = top.clamp(screen.top + margin, max_top);
    D2D_RECT_F {
        left: l,
        top: t,
        right: l + pill_w,
        bottom: t + pill_h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_target_and_dragging_snap_while_hover_switches_glide_smoothly() {
        let t0 = Instant::now();
        let mut tween = RectTween::default();
        let a = Rect::new(0, 0, 400, 300);
        let b = Rect::new(200, 100, 1000, 700);
        let c = Rect::new(0, 0, 1920, 1080);

        assert_eq!(
            tween.update(Some(a), false, t0, true),
            Some(RectF::from_rect(a))
        );
        assert!(!tween.running(t0, true));

        let t1 = t0 + Duration::from_millis(55);
        tween.update(Some(b), false, t0, true);
        assert!(tween.running(t1, true));
        let mid = tween.update(Some(b), false, t1, true).expect("mid");
        assert!(mid.left > 0.0 && mid.left < 200.0 && mid.right > 400.0 && mid.right < 1000.0);

        let retarget = tween.update(Some(c), false, t1, true).expect("retarget");
        assert!((retarget.left - mid.left).abs() < 1e-4);

        let done = t1 + MORPH_DUR;
        assert_eq!(
            tween.update(Some(c), false, done, true),
            Some(RectF::from_rect(c))
        );
        assert!(!tween.running(done, true));

        let drag_mid = tween.update(Some(a), true, done + Duration::from_millis(10), true);
        assert_eq!(drag_mid, Some(RectF::from_rect(a)));
        assert!(!tween.running(done + Duration::from_millis(10), true));
    }

    #[test]
    fn badge_formats_commas_truncates_and_tucks_at_top_edge() {
        assert_eq!(format_badge(None, 1280, 720), "1,280 × 720");
        assert_eq!(format_badge(Some("  "), 800, 600), "800 × 600");
        assert_eq!(
            format_badge(Some("OBS Studio"), 1920, 1080),
            "OBS Studio · 1,920 × 1,080"
        );
        let out = format_badge(
            Some("Very Long Window Title Exceeding Limit 2026"),
            1340,
            928,
        );
        assert!(out.contains("… · 1,340 × 928"), "{out}");

        let screen = RectF {
            left: 0.0,
            top: 0.0,
            right: 1920.0,
            bottom: 1080.0,
        };
        let mid = RectF {
            left: 200.0,
            top: 200.0,
            right: 800.0,
            bottom: 600.0,
        };
        let above = place_badge(mid, 140.0, 24.0, 1.0, screen);
        assert!(above.bottom <= mid.top && above.left > mid.left);
        let full = place_badge(screen, 140.0, 24.0, 1.0, screen);
        assert!(full.top >= screen.top + 8.0 && full.left >= screen.left + 8.0);
    }

    #[test]
    fn open_and_close_fades_progress_smoothly_and_snap_when_disabled() {
        assert_eq!(OPEN_DUR, Duration::from_millis(130));
        assert_eq!(CLOSE_DUR, Duration::from_millis(100));
        let t0 = Instant::now();
        for dur in [OPEN_DUR, CLOSE_DUR] {
            assert_eq!(ease_out(t0, dur, t0, true), 0.0);
            let mid = ease_out(t0, dur, t0 + dur / 2, true);
            assert!(mid > 0.5 && mid < 1.0, "expected ease-out curve: {mid}");
            assert_eq!(ease_out(t0, dur, t0 + dur, true), 1.0);
            assert_eq!(ease_out(t0, dur, t0, false), 1.0);
        }
    }
}
