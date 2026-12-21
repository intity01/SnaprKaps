//! Window recordings: the mouse pointer drawn here, and a new window size shown only once it holds.

use super::{CaptureSource, Held};
use crate::pointer::{self, Pointer, Shot};
use crate::scale::letterbox_place;

/// How long a new window size must hold before it is shown, in 100 ns. Windows reports the new
/// size before the window has been drawn at it, so the first pictures still hold parts of the old
/// window.
const SETTLE: i64 = 800_000;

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

    pub fn waiting(&self) -> bool {
        self.new.is_some()
    }
}

#[derive(Default)]
pub(super) struct PointerState {
    at: Option<Pointer>,
    shot: Option<Shot>,
}

impl PointerState {
    /// The pointer's picture and its top-left corner on a picture the size of the window.
    fn on_window(&self) -> Option<(&Shot, i32, i32)> {
        let (p, shot) = (self.at?, self.shot.as_ref()?);
        Some((shot, p.x - shot.hot_x, p.y - shot.hot_y))
    }
}

impl CaptureSource {
    /// Reads the pointer. `true` when it moved or changed since it was last read.
    pub(super) fn pointer_moved(&mut self) -> bool {
        let Some(hwnd) = self.window_hwnd else {
            return false;
        };
        let (w, h) = self.shown_content;
        let now = pointer::pointer_over(hwnd, w, h);
        let moved = now != self.pointer.at;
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
