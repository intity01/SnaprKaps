//! Per-window message inbox for the Win32 editor/settings windows.

use std::cell::RefCell;
use std::collections::HashMap;

use egui::Event;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::HCURSOR;

use crate::keys;

#[derive(Clone, Copy, Debug)]
pub struct RawKey {
    pub vk: u16,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

/// What happened to a window since the last frame.
#[derive(Default)]
pub struct Inbox {
    pub events: Vec<Event>,
    pub raw_keys: Vec<RawKey>,
    pub resized: Option<(u32, u32)>,
    pub dpi: Option<u32>,
    pub close: bool,
    pub dirty: bool,
    pub focused: Option<bool>,
    /// Set by the editor after each frame; shown on WM_SETCURSOR.
    pub cursor: Option<HCURSOR>,
    pub tracking: bool,
    pub utf16: keys::Utf16,
    /// The smallest inside of the window the user can drag it to, in points.
    pub min: Option<egui::Vec2>,
}

thread_local! {
    static INBOXES: RefCell<HashMap<isize, Inbox>> = RefCell::new(HashMap::new());
}

pub fn with_inbox<R>(hwnd: HWND, f: impl FnOnce(&mut Inbox) -> R) -> R {
    INBOXES.with(|m| f(m.borrow_mut().entry(hwnd.0 as isize).or_default()))
}

pub fn forget(hwnd: HWND) {
    INBOXES.with(|m| m.borrow_mut().remove(&(hwnd.0 as isize)));
}
