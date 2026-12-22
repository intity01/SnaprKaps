//! Window recordings: the mouse pointer drawn here, and a new window size shown only once it holds.

use super::{CaptureSource, Held};
use crate::pointer::{self, Pointer, Shot};
use crate::scale::letterbox_place;

/// How long a new window size must hold before it is shown, in 100 ns. Windows reports the new
/// size before the window has been drawn at it, so the first pictures still hold parts of the old
/// window: for about 250 ms after a window is maximised.
const SETTLE: i64 = 3_000_000;

#[derive(Default)]
pub(super) struct SizeGate {
    shown: Option<(i32, i32)>,
    /// A new size, and when it was first seen.
    new: Option<((i32, i32), i64)>,
}

impl SizeGate {
    /// A picture of `size` drawn at `at` arrived. `true` = show it.
    pub fn arrived(&mut self, size: (i32, i32), at: i64) -> bool {
        if self.shown.is_none() || self.shown == Some(size) {
            self.shown = Some(size);
            self.new = None;
            return true;
        }
        match self.new {
            Some((s, _)) if s == size => self.idle(at),
            _ => {
                self.new = Some((size, at));
                false
            }
        }
    }

    /// No newer picture by `now`. `true` = the one of a new size, kept back, may be shown now.
    pub fn idle(&mut self, now: i64) -> bool {
        match self.new {
            Some((size, since)) if now - since >= SETTLE => {
                self.shown = Some(size);
                self.new = None;
                true
            }
            _ => false,
        }
    }

    /// `true` once a picture was shown.
    pub fn started(&self) -> bool {
        self.shown.is_some()
    }

    pub fn waiting(&self) -> bool {
        self.new.is_some()
    }
}

/// The pointer's place on a window being dragged.
struct Grip {
    at: Pointer,
    size: (u32, u32),
    /// How fast the pointer went when it was read there, in pixels a read; 0 = the true place.
    speed: i32,
}

#[derive(Default)]
pub(super) struct PointerState {
    pub(super) at: Option<Pointer>,
    shot: Option<Shot>,
    /// The last read, and how far the pointer went before it.
    last: (Option<Pointer>, i32),
    grip: Option<Grip>,
}

impl PointerState {
    /// Where to draw the pointer read at `live`. A window being dragged follows the pointer a
    /// little late, so a read is off by as much as the pointer is fast. The pointer is kept where
    /// it was read at its slowest. A maximised window that is dragged gets its old size back in
    /// the middle of the drag: with a new size the pointer takes hold again.
    pub(super) fn follow(
        &mut self,
        live: Option<Pointer>,
        moving: bool,
        size: (u32, u32),
    ) -> Option<Pointer> {
        let step = match (self.last.0, live) {
            (Some(a), Some(b)) => (a.screen.0 - b.screen.0).abs() + (a.screen.1 - b.screen.1).abs(),
            _ => i32::MAX,
        };
        // Two reads, as the window may be late by more than one.
        let speed = step.max(self.last.1);
        let before = std::mem::replace(&mut self.last, (live, step));
        if !moving {
            self.grip = None;
            return live;
        }
        match (&mut self.grip, live) {
            (Some(grip), Some(p)) if grip.size == size => {
                if speed == 0 || speed < grip.speed {
                    (grip.at, grip.speed) = (p, speed);
                }
                grip.at.shape = p.shape;
            }
            (Some(grip), None) if grip.size == size => {}
            (None, Some(_)) if before.1 == 0 => {
                // It stood still until now, when the window was not late yet.
                self.grip = before.0.map(|at| Grip { at, size, speed: 0 });
            }
            _ => self.grip = live.map(|at| Grip { at, size, speed }),
        }
        self.grip.as_ref().map(|g| g.at)
    }

    /// The pointer's picture and its top-left corner on a picture the size of the window.
    fn on_window(&self) -> Option<(&Shot, i32, i32)> {
        let (p, shot) = (self.at?, self.shot.as_ref()?);
        Some((shot, p.x - shot.hot_x, p.y - shot.hot_y))
    }
}

impl CaptureSource {
    /// Copies the picture that was kept back. `false` = there is none.
    pub(super) fn show_kept_back(&mut self, out_bgra: &mut [u8]) -> Result<bool, String> {
        let Some(frame) = self.kept_back.take() else {
            return Ok(false);
        };
        let copied = frame
            .ContentSize()
            .map_err(|e| format!("ContentSize: {e}"))
            .and_then(|size| self.copy_frame_to_buf(&frame, size, out_bgra));
        let _ = frame.Close();
        copied.map(|()| true)
    }

    pub(super) fn drop_kept_back(&mut self) {
        if let Some(frame) = self.kept_back.take() {
            let _ = frame.Close();
        }
    }

    /// Reads the pointer. `true` when it moved or changed since it was last read.
    pub(super) fn pointer_moved(&mut self) -> bool {
        let Some(hwnd) = self.window_hwnd else {
            return false;
        };
        let (w, h) = self.shown_content;
        let live = pointer::pointer_over(hwnd, w, h);
        let now = self.pointer.follow(live, pointer::moving(hwnd), (w, h));
        let spot = |p: Option<Pointer>| p.map(|p| (p.x, p.y, p.shape));
        let moved = spot(now) != spot(self.pointer.at);
        self.pointer.at = now;
        if let Some(p) = now {
            if self.pointer.shot.as_ref().map(|s| s.shape) != Some(p.shape) {
                self.pointer.shot = pointer::shoot(p.shape);
            }
        }
        moved
    }

    /// Puts the newest picture, with the pointer over it, where the next conversion or
    /// [`Self::fetch`] takes it from.
    pub(super) fn show_pointer(&mut self, out_bgra: &mut [u8]) {
        if self.held == Held::Buffer {
            let n = out_bgra.len().min(self.clean.len());
            out_bgra[..n].copy_from_slice(&self.clean[..n]);
            self.paint_pointer(out_bgra);
            return;
        }
        // On the card the picture is as large as the window, so no fitting is needed.
        let at = self.pointer.on_window();
        if let Some(convert) = &mut self.convert {
            // A pointer the card could not take is left out; the recording goes on.
            if convert.point(at).is_err() {
                let _ = convert.point(None);
            }
        }
        self.held = Held::Card;
    }

    /// Draws the pointer over `bgra`, the window's picture fitted into the recording.
    pub(super) fn paint_pointer(&self, bgra: &mut [u8]) {
        let (Some(p), Some(shot)) = (self.pointer.at, &self.pointer.shot) else {
            return;
        };
        let (w, h) = self.shown_content;
        let (scale, left, top) = letterbox_place(w, h, self.width, self.height);
        let x = left + f64::from(p.x) * scale;
        let y = top + f64::from(p.y) * scale;
        pointer::paint(bgra, self.width, self.height, shot, x, y, scale);
    }
}
