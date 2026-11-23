//! The capture hotkey from the settings, registered on the main window.

use std::cell::RefCell;

use snapr_settings::Hotkey;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
};

pub const HOTKEY_ID: i32 = 1;

thread_local! {
    /// The hotkey as shown in the tray, e.g. "Ctrl+Alt+S"; empty when none is registered.
    static HOTKEY_LABEL: RefCell<String> = const { RefCell::new(String::new()) };
}

pub fn hotkey_label() -> String {
    HOTKEY_LABEL.with(|l| l.borrow().clone())
}

/// Registers `k` as the capture hotkey.
fn register(hwnd: HWND, k: Hotkey) -> bool {
    let mut mods = MOD_NOREPEAT;
    for (on, m) in [
        (k.ctrl, MOD_CONTROL),
        (k.alt, MOD_ALT),
        (k.shift, MOD_SHIFT),
        (k.win, MOD_WIN),
    ] {
        if on {
            mods |= m;
        }
    }
    // SAFETY: registers a hotkey for our own window.
    let ok = unsafe { RegisterHotKey(Some(hwnd), HOTKEY_ID, mods, k.vk) }.is_ok();
    if ok {
        HOTKEY_LABEL.with(|l| *l.borrow_mut() = k.label());
    }
    ok
}

/// Registers the configured hotkey, falling back to the default; problems go to `problems`.
pub fn register_hotkey(hwnd: HWND, wanted: Hotkey, problems: &mut Vec<String>) {
    if register(hwnd, wanted) {
        return;
    }
    let default = Hotkey::default();
    if wanted != default && register(hwnd, default) {
        problems.push(format!(
            "{} is already used by another app; using {} instead.",
            wanted.label(),
            default.label()
        ));
    } else {
        problems.push(format!(
            "{} is already used by another app. Use the tray icon to capture.",
            wanted.label()
        ));
    }
}
