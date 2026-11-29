//! Global hotkeys registered on the main window, with atomic rebinding, probe, and Try mode.

use std::cell::RefCell;

use snapr_settings::{global_entries, Hotkey, Settings};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};

pub const ID_CAPTURE: i32 = 1;
pub const ID_FULLSCREEN: i32 = 2;
pub const ID_REPEAT: i32 = 3;
pub const ID_LAST_EDITOR: i32 = 4;
const ID_PROBE: i32 = 98;
const ID_TRY: i32 = 99;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotkeyAction {
    Capture,
    Fullscreen,
    Repeat,
    LastEditor,
    TryHeard,
}

#[derive(Default)]
struct HotkeyState {
    active: [Option<Hotkey>; 4],
    try_key: Option<Hotkey>,
    suspended: Option<(usize, Hotkey)>,
}

thread_local! {
    static STATE: RefCell<HotkeyState> = const {
        RefCell::new(HotkeyState { active: [None; 4], try_key: None, suspended: None })
    };
}

pub fn hotkey_label() -> String {
    STATE.with(|s| s.borrow().active[0].map_or_else(String::new, |k| k.label()))
}

pub fn action_for(id: i32) -> Option<HotkeyAction> {
    match id {
        ID_CAPTURE => Some(HotkeyAction::Capture),
        ID_FULLSCREEN => Some(HotkeyAction::Fullscreen),
        ID_REPEAT => Some(HotkeyAction::Repeat),
        ID_LAST_EDITOR => Some(HotkeyAction::LastEditor),
        ID_TRY => Some(HotkeyAction::TryHeard),
        _ => None,
    }
}

fn mods(k: Hotkey) -> HOT_KEY_MODIFIERS {
    let mut m = MOD_NOREPEAT;
    for (on, bit) in [
        (k.ctrl, MOD_CONTROL),
        (k.alt, MOD_ALT),
        (k.shift, MOD_SHIFT),
        (k.win, MOD_WIN),
    ] {
        if on {
            m |= bit;
        }
    }
    m
}

fn reg(hwnd: HWND, id: i32, k: Hotkey) -> bool {
    // SAFETY: registering a hotkey on our live main UI window.
    unsafe { RegisterHotKey(Some(hwnd), id, mods(k), k.vk) }.is_ok()
}

fn unreg(hwnd: HWND, id: i32) {
    // SAFETY: unregistering a hotkey on our live main UI window.
    let _ = unsafe { UnregisterHotKey(Some(hwnd), id) };
}

fn slots_from(s: &Settings) -> [Option<Hotkey>; 4] {
    [
        Some(s.hotkey),
        s.hotkey_fullscreen,
        s.hotkey_repeat,
        s.hotkey_last_editor,
    ]
}

pub fn register_initial(hwnd: HWND, settings: &Settings, problems: &mut Vec<String>) {
    let wanted = slots_from(settings);
    let mut active = [None; 4];

    if let Some(main_key) = wanted[0] {
        if reg(hwnd, ID_CAPTURE, main_key) {
            active[0] = Some(main_key);
        } else {
            let def = Hotkey::default();
            if main_key != def && reg(hwnd, ID_CAPTURE, def) {
                active[0] = Some(def);
                problems.push(format!(
                    "{} is already used by another app; using {} instead.",
                    main_key.label(),
                    def.label()
                ));
            } else {
                problems.push(format!(
                    "{} is already used by another app. Use the tray icon to capture.",
                    main_key.label()
                ));
            }
        }
    }

    for (idx, maybe_key) in wanted.iter().enumerate().skip(1) {
        if let Some(k) = *maybe_key {
            let id = idx as i32 + 1;
            if reg(hwnd, id, k) {
                active[idx] = Some(k);
            } else {
                problems.push(format!(
                    "Secondary hotkey {} could not be registered (already in use).",
                    k.label()
                ));
            }
        }
    }
    STATE.with(|s| s.borrow_mut().active = active);
}

/// Atomically rebinds all 4 global hotkeys; rolls back to previous bindings if any slot fails.
pub fn rebind_all(hwnd: HWND, settings: &Settings) -> Result<(), String> {
    arm_try(hwnd, None);
    let wanted = slots_from(settings);
    let prev = STATE.with(|s| s.borrow().active);

    for (i, slot) in prev.iter().enumerate() {
        if slot.is_some() {
            unreg(hwnd, i as i32 + 1);
        }
    }

    let mut installed = [None; 4];
    for (i, maybe_k) in wanted.iter().enumerate() {
        let Some(k) = *maybe_k else { continue };
        let id = i as i32 + 1;
        if reg(hwnd, id, k) {
            installed[i] = Some(k);
        } else {
            for (j, old_new) in installed.iter().enumerate() {
                if old_new.is_some() {
                    unreg(hwnd, j as i32 + 1);
                }
            }
            let mut restored = [None; 4];
            for (j, old_k) in prev.iter().enumerate() {
                if let Some(k2) = *old_k {
                    if reg(hwnd, j as i32 + 1, k2) {
                        restored[j] = Some(k2);
                    }
                }
            }
            STATE.with(|s| s.borrow_mut().active = restored);
            return Err(format!(
                "{} is already registered by another application.",
                k.label()
            ));
        }
    }
    let _ = global_entries(settings);
    STATE.with(|s| s.borrow_mut().active = installed);
    Ok(())
}

/// Checks whether `k` is free (or already owned by snapr's own active bindings).
pub fn probe_hotkey(hwnd: HWND, k: Hotkey) -> bool {
    let owned = STATE.with(|s| {
        let st = s.borrow();
        st.active.contains(&Some(k)) || st.try_key == Some(k)
    });
    if owned {
        return true;
    }
    let ok = reg(hwnd, ID_PROBE, k);
    if ok {
        unreg(hwnd, ID_PROBE);
    }
    ok
}

/// Arms or clears the temporary `[Try]` hotkey listener on the UI thread.
pub fn arm_try(hwnd: HWND, target: Option<Hotkey>) {
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        if st.try_key.take().is_some() {
            unreg(hwnd, ID_TRY);
        }
        if let Some((idx, k)) = st.suspended.take() {
            if reg(hwnd, idx as i32 + 1, k) {
                st.active[idx] = Some(k);
            }
        }
        if let Some(k) = target {
            if let Some(idx) = st.active.iter().position(|x| *x == Some(k)) {
                unreg(hwnd, idx as i32 + 1);
                st.active[idx] = None;
                st.suspended = Some((idx, k));
            }
            if reg(hwnd, ID_TRY, k) {
                st.try_key = Some(k);
            }
        }
    });
}
