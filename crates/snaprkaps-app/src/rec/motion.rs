//! Everything that moves on one piece of glass, as numbers over time. When nothing moves it
//! asks for no frames at all.

use std::time::Instant;

use snaprkaps_core::glass::{FADE_IN_MS, MORPH_MS, RIM_FADE_MS, THUMB_MS, TIP_FADE_MS};
use snaprkaps_core::Rect;
use snaprkaps_overlay::glass::Tween;
use snaprkaps_overlay::{tip_alpha, Press, TIP_DELAY};

use super::sheet::Sheet;

/// Milliseconds between frames while something moves.
const FRAME_MS: u32 = 10;
const POP_MS: u64 = 420;
/// How small a panel starts when it opens.
const POP_FROM: f32 = 0.86;

/// The look of one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// Width of the glass, in logical pixels.
    pub width: f32,
    /// Where its middle is on the desktop, in pixels.
    pub middle: f32,
    /// Strength of what stands on the glass.
    pub words: f32,
    /// Left edge and width of the light key.
    pub thumb: (f32, f32),
    pub rim: (f32, (f32, f32)),
    /// Strength and size of the whole piece while it opens.
    pub open: (f32, f32),
    pub pointed: Option<usize>,
    /// The button that is held or springing back, and its size.
    pub held: Option<(usize, f32)>,
    pub tip: f32,
}

pub struct Motion {
    pub animate: bool,
    width: Tween,
    middle: Tween,
    words: Tween,
    thumb: (Tween, Tween),
    rim: Tween,
    rim_at: (f32, f32),
    fade: Tween,
    pop: Tween,
    pointed: Option<usize>,
    since: Instant,
    /// The pointed part has no name to show, or was clicked.
    quiet: bool,
    press: Press,
    pressed: Option<usize>,
    /// The mouse button is still held.
    down: bool,
}

impl Motion {
    /// Glass `width` wide that opens now; with `pop` it also grows a little.
    pub fn new(
        sheet: &Sheet,
        width: f32,
        middle: i32,
        pop: bool,
        animate: bool,
        now: Instant,
    ) -> Self {
        let (x, w) = sheet.thumbs().first().copied().unwrap_or_default();
        let mut m = Self {
            animate,
            width: Tween::spring(width, MORPH_MS),
            middle: Tween::ease(middle as f32, MORPH_MS),
            words: Tween::ease(1.0, FADE_IN_MS),
            thumb: (Tween::spring(x, THUMB_MS), Tween::spring(w, THUMB_MS)),
            rim: Tween::ease(0.0, RIM_FADE_MS),
            rim_at: (0.0, 0.0),
            fade: Tween::ease(0.0, TIP_FADE_MS),
            pop: Tween::spring(if pop { POP_FROM } else { 1.0 }, POP_MS),
            pointed: None,
            since: now,
            quiet: true,
            press: Press::default(),
            pressed: None,
            down: false,
        };
        m.fade.go(1.0, now, animate);
        m.pop.go(1.0, now, animate);
        m
    }

    /// The sheet changed. `step` says that it now shows something else altogether, which fades
    /// in; otherwise its parts are the same ones in a new state.
    pub fn change(&mut self, sheet: &Sheet, width: f32, middle: i32, step: bool, now: Instant) {
        let animate = self.animate;
        self.width.go(width, now, animate);
        self.middle.go(middle as f32, now, animate);
        let (x, w) = sheet.thumbs().first().copied().unwrap_or_default();
        if step {
            self.words.jump(0.0);
            self.words.go(1.0, now, animate);
            (self.pointed, self.pressed, self.quiet) = (None, None, true);
            self.down = false;
            self.press = Press::default();
            self.thumb.0.jump(x);
            self.thumb.1.jump(w);
        } else {
            self.thumb.0.go(x, now, animate);
            self.thumb.1.go(w, now, animate);
        }
    }

    /// The pointer is at `at` on the glass (logical pixels), or away from it.
    pub fn point(&mut self, at: Option<(f32, f32)>, sheet: &Sheet, now: Instant) {
        self.rim
            .go(f32::from(u8::from(at.is_some())), now, self.animate);
        if let Some(at) = at {
            self.rim_at = at;
        }
        let pointed = at.and_then(|at| sheet.hit(at).or_else(|| sheet.named(at)));
        if pointed != self.pointed {
            (self.pointed, self.since) = (pointed, now);
            let part = pointed.and_then(|i| sheet.parts.get(i));
            self.quiet = part.is_none_or(|p| p.name.is_empty());
        }
    }

    /// The button went down on part `i`. A click never shows a name.
    pub fn press(&mut self, i: usize, now: Instant) {
        self.press.advance(true, Some(i), now);
        (self.pressed, self.down, self.quiet) = (Some(i), true, true);
    }

    /// The button is up again; returns the part it was pressed on.
    pub fn release(&mut self, now: Instant) -> Option<usize> {
        self.press.advance(false, None, now);
        std::mem::take(&mut self.down)
            .then_some(self.pressed)
            .flatten()
    }

    /// Where the width will come to rest.
    pub fn width_target(&self) -> f32 {
        self.width.target()
    }

    pub fn settled(&self, now: Instant) -> bool {
        !self.width.running(now) && !self.middle.running(now)
    }

    /// Jumps to the end of the width change, as when the bar is taken by the pointer.
    pub fn settle(&mut self, middle: i32) {
        self.width.jump(self.width.target());
        self.middle.jump(middle as f32);
    }

    pub fn frame(&self, now: Instant) -> Frame {
        let words = self.words.value(now);
        // As in the mock-up, the first fifth of the fade shows nothing.
        let words = ((words - 0.2) / 0.8).clamp(0.0, 1.0);
        let tip = if self.quiet {
            0.0
        } else {
            tip_alpha(self.since, now, self.animate)
        };
        Frame {
            width: self.width.value(now),
            middle: self.middle.value(now),
            words,
            thumb: (self.thumb.0.value(now), self.thumb.1.value(now)),
            rim: (self.rim.value(now), self.rim_at),
            open: (self.fade.value(now), self.pop.value(now).min(1.0)),
            pointed: self.pointed,
            held: self
                .pressed
                .map(|i| (i, self.press.scale(i, now, self.animate))),
            tip,
        }
    }

    fn running(&self, now: Instant) -> bool {
        let all = [
            &self.width,
            &self.middle,
            &self.words,
            &self.thumb.0,
            &self.thumb.1,
            &self.rim,
            &self.fade,
            &self.pop,
        ];
        all.iter().any(|t| t.running(now)) || self.press.running(now, self.animate)
    }

    /// Milliseconds until the next frame is due; `None` when nothing moves.
    pub fn next(&self, now: Instant) -> Option<u32> {
        if self.running(now) {
            return Some(FRAME_MS);
        }
        if self.quiet || tip_alpha(self.since, now, self.animate) >= 1.0 {
            return None;
        }
        let wait = (self.since + TIP_DELAY).saturating_duration_since(now);
        Some((wait.as_millis() as u32 + 1).max(FRAME_MS))
    }
}

/// The middle of a piece of glass on the desktop: where it wants to be, and where the screen
/// lets it be. A wide step near an edge moves the glass, the next narrow one brings it back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Centre {
    wanted: i32,
    pub at: i32,
}

impl Centre {
    /// Put here by hand.
    pub fn at(at: i32) -> Self {
        Self { wanted: at, at }
    }

    pub fn new(wanted: i32, w: i32, work: Rect) -> Self {
        let mut centre = Self::at(wanted);
        centre.fit(w, work);
        centre
    }

    /// The middle for a piece `w` wide, as near to the wanted one as `work` allows.
    pub fn fit(&mut self, w: i32, work: Rect) -> i32 {
        let (from, to) = (work.left + w / 2, work.right - w / 2);
        self.at = self.wanted.clamp(from, to.max(from));
        self.at
    }
}

#[cfg(test)]
#[path = "motion_tests.rs"]
mod tests;
