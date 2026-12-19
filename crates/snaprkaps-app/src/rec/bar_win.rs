//! The recording bar as the rest of the app sees it. Its pieces are in `bar_state`, the mouse
//! is handled in `bar_proc`.

use std::cell::RefCell;

use snaprkaps_annotate::Image;
use snaprkaps_capture::Gpu;
use snaprkaps_core::{Point, Rect};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetTimer};
use windows_core::Result;

use super::bar_cmd::BarViewState;
use super::bar_state::Bar;

pub const CMD_TICK: usize = 999;
pub const CMD_FRAME_CHANGED: usize = 998;
pub(super) const TICK_TIMER: usize = 1;
pub(super) const MOVE_TIMER: usize = 2;

thread_local! {
    pub(super) static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

/// The bar's handle. One bar exists at a time, on the thread that made it.
pub struct RecBarWin {
    hwnd: HWND,
}

fn with(body: impl FnOnce(&mut Bar)) {
    BAR.with(|b| {
        if let Some(bar) = b.try_borrow_mut().ok().as_mut().and_then(|b| b.as_mut()) {
            body(bar);
        }
    });
}

impl RecBarWin {
    /// Docks a bar to `target` and shows it. Its tick and its buttons arrive at `to`.
    /// It draws with `gpu` if that still works.
    pub fn create(
        to: (HWND, u32),
        target: Rect,
        view: BarViewState,
        gpu: Option<Gpu>,
    ) -> Result<Self> {
        drop(BAR.take());
        let mut bar = Bar::new(to, target, view, gpu)?;
        let hwnd = bar.bar.win.0;
        bar.step();
        BAR.set(Some(bar));
        // SAFETY: a timer on our own window.
        unsafe { SetTimer(Some(hwnd), TICK_TIMER, 250, None) };
        Ok(Self { hwnd })
    }

    pub fn update(&self, view: BarViewState) {
        with(|bar| bar.show(view));
    }

    /// A new sound level, from 0 to 1.
    pub fn hear(&self, level: f32) {
        with(|bar| bar.hear(level));
    }

    /// The saved clip's first frame.
    pub fn set_picture(&self, image: &Image) {
        with(|bar| bar.set_picture(image));
    }

    /// The countdown's number in the middle of `target`, or none.
    pub fn count(&self, target: Rect, n: Option<u32>) {
        with(|bar| bar.count(target, n));
    }

    /// True if the mouse pointer is over the bar or its panel.
    pub fn contains_cursor(&self) -> bool {
        let mut pt = POINT::default();
        // SAFETY: plain query with a live out-pointer.
        if unsafe { GetCursorPos(&mut pt) }.is_err() {
            return false;
        }
        let at = Point::new(pt.x, pt.y);
        let mut over = false;
        with(|bar| {
            let panel = bar.panel.as_ref().map(|p| p.win.rect());
            over = bar.bar.win.rect().contains(at) || panel.is_some_and(|r| r.contains(at));
        });
        over
    }

    /// Takes the bar off the screen for good.
    pub fn close(&self) {
        // The windows go away after the bar is free again: closing them sends messages.
        let bar = BAR.with(|b| {
            let mut b = b.try_borrow_mut().ok()?;
            b.take_if(|b| b.bar.win.0 == self.hwnd)
        });
        drop(bar);
    }
}

impl Drop for RecBarWin {
    fn drop(&mut self) {
        self.close();
    }
}
