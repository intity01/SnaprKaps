//! Global hotkeys registered on the main window, with gap-free rebinding, probe, and Try mode.

use std::cell::RefCell;

use crate::host::thai_ui;
use snaprkaps_core::capture_keys::{Chord, Modifiers};
use snaprkaps_settings::rebind::{self, Bindings, Bound, Staged};
use snaprkaps_settings::{Hotkey, Settings};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};

/// What each binding slot does, in `slots_from` order.
const SLOT_ACTIONS: [HotkeyAction; rebind::SLOTS] = [
    HotkeyAction::Capture,
    HotkeyAction::Fullscreen,
    HotkeyAction::Repeat,
    HotkeyAction::LastEditor,
    HotkeyAction::Record,
];
const ID_PROBE: i32 = 98;
const ID_TRY: i32 = 99;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotkeyAction {
    Capture,
    Fullscreen,
    Repeat,
    LastEditor,
    Record,
    TryHeard,
}

#[derive(Default)]
struct HotkeyState {
    active: Bindings,
    try_key: Option<Hotkey>,
    suspended: Option<(usize, Bound)>,
}

thread_local! {
    static STATE: RefCell<HotkeyState> = const {
        RefCell::new(HotkeyState { active: [None; rebind::SLOTS], try_key: None, suspended: None })
    };
}

pub fn hotkey_label() -> String {
    STATE.with(|s| s.borrow().active[0].map_or_else(String::new, |b| b.key.label()))
}

pub fn record_hotkey_label() -> String {
    STATE.with(|s| s.borrow().active[4].map_or_else(String::new, |b| b.key.label()))
}

pub fn action_for(id: i32) -> Option<HotkeyAction> {
    if id == ID_TRY {
        return Some(HotkeyAction::TryHeard);
    }
    STATE.with(|s| {
        s.borrow()
            .active
            .iter()
            .position(|b| b.is_some_and(|b| b.id == id))
            .map(|slot| SLOT_ACTIONS[slot])
    })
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

fn slots_from(s: &Settings) -> [Option<Hotkey>; rebind::SLOTS] {
    [
        Some(s.hotkey),
        s.hotkey_fullscreen,
        s.hotkey_repeat,
        s.hotkey_last_editor,
        s.hotkey_record,
    ]
}

/// Registers every shortcut from the settings; true when at least one could not be taken.
pub fn register_initial(hwnd: HWND, settings: &Settings, problems: &mut Vec<String>) -> bool {
    let before = problems.len();
    let wanted = slots_from(settings);
    let mut active: Bindings = [None; rebind::SLOTS];

    if let Some(main_key) = wanted[0] {
        if reg(hwnd, 1, main_key) {
            active[0] = Some(Bound {
                id: 1,
                key: main_key,
            });
        } else {
            let def = Hotkey::default();
            // The default stands in only when no other shortcut is set to it.
            let free = main_key != def && !wanted[1..].contains(&Some(def));
            if free && reg(hwnd, 1, def) {
                active[0] = Some(Bound { id: 1, key: def });
                let (wanted, used) = (main_key.label(), def.label());
                problems.push(if thai_ui() {
                    format!("แอปอื่นใช้ปุ่ม {wanted} อยู่ จึงใช้ {used} แทน")
                } else {
                    format!("Another app is using {wanted}, so SnaprKaps uses {used}. Pick another key in Settings > Shortcuts.")
                });
            } else {
                let wanted = main_key.label();
                problems.push(if thai_ui() {
                    format!("แอปอื่นใช้ปุ่ม {wanted} อยู่ จับภาพจากไอคอน tray ได้")
                } else {
                    format!(
                        "Another app is using {wanted}. Capture from the tray icon, or pick another key in Settings > Shortcuts."
                    )
                });
            }
        }
    }

    for (idx, maybe_key) in wanted.iter().enumerate().skip(1) {
        if let Some(k) = *maybe_key {
            let id = idx as i32 + 1;
            if reg(hwnd, id, k) {
                active[idx] = Some(Bound { id, key: k });
            } else {
                let key = k.label();
                problems.push(if thai_ui() {
                    format!("ลงทะเบียนปุ่มลัด {key} ไม่ได้ (มีแอปอื่นใช้อยู่)")
                } else {
                    format!("Another app is using {key}. Close that app, or pick another key in Settings > Shortcuts.")
                });
            }
        }
    }
    set_active(active);
    problems.len() > before
}

/// Releases every registered shortcut and registers them again (after the old version closed).
pub fn reregister(hwnd: HWND, settings: &Settings, problems: &mut Vec<String>) -> bool {
    let active = STATE.with(|s| s.borrow().active);
    for b in active.into_iter().flatten() {
        unreg(hwnd, b.id);
    }
    register_initial(hwnd, settings, problems)
}

/// Records what is registered, and tells the capture-key hook to let those keys through.
fn set_active(active: Bindings) {
    crate::win_keys::set_own(active.map(|b| {
        b.map(|b| {
            let held = Modifiers {
                ctrl: b.key.ctrl,
                alt: b.key.alt,
                shift: b.key.shift,
                win: b.key.win,
            };
            (b.id, Chord { vk: b.key.vk, held })
        })
    }));
    STATE.with(|s| s.borrow_mut().active = active);
}

/// Registers the new keys next to the old ones, which keep working. `commit` releases the old
/// ones once the settings are saved; `abort` releases the new ones. Only a key that differs
/// from `previous` can make this fail.
pub fn stage_rebind(
    hwnd: HWND,
    settings: &Settings,
    previous: &Settings,
    thai: bool,
) -> Result<Staged, String> {
    arm_try(hwnd, None);
    let old = STATE.with(|s| s.borrow().active);
    let wanted = slots_from(settings);
    let before = slots_from(previous);
    let changed = std::array::from_fn(|i| wanted[i] != before[i]);
    let register = |id, k| reg(hwnd, id, k);
    rebind::stage(old, wanted, changed, register, |id| unreg(hwnd, id)).map_err(|k| {
        let key = k.label();
        if thai {
            format!("แอปอื่นใช้ปุ่ม {key} อยู่ ปุ่มเดิมยังใช้ได้")
        } else {
            format!("Another app is using {key}, so your previous shortcut still applies. Close that app, or pick another key.")
        }
    })
}

pub fn commit(hwnd: HWND, staged: Staged) {
    set_active(staged.commit(|id| unreg(hwnd, id)));
}

pub fn abort(hwnd: HWND, staged: Staged) {
    set_active(staged.abort(|id| unreg(hwnd, id)));
}

/// Checks whether `k` is free (or already owned by SnaprKaps's own active bindings).
pub fn probe_hotkey(hwnd: HWND, k: Hotkey) -> bool {
    let owned = STATE.with(|s| {
        let st = s.borrow();
        st.active.iter().flatten().any(|b| b.key == k) || st.try_key == Some(k)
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
    crate::win_keys::pause(target.is_some());
    let lost = STATE.with(|s| {
        let mut st = s.borrow_mut();
        if st.try_key.take().is_some() {
            unreg(hwnd, ID_TRY);
        }
        let mut lost = restore_suspended(hwnd, &mut st);
        if let Some(k) = target {
            let held = st
                .active
                .iter()
                .enumerate()
                .find_map(|(i, b)| b.filter(|b| b.key == k).map(|b| (i, b)));
            if let Some((idx, b)) = held {
                unreg(hwnd, b.id);
                st.active[idx] = None;
                st.suspended = Some((idx, b));
            }
            if reg(hwnd, ID_TRY, k) {
                st.try_key = Some(k);
            } else {
                lost = lost.or(restore_suspended(hwnd, &mut st));
            }
        }
        lost
    });
    // The hook's list follows: a key that could not be restored is replaced like any other.
    set_active(STATE.with(|s| s.borrow().active));
    if let Some(k) = lost {
        let key = k.label();
        crate::host::warn_async(if thai_ui() {
            format!("ปุ่มลัด {key} ใช้ไม่ได้แล้ว เพราะแอปอื่นนำไปใช้ระหว่างที่ลองกด")
        } else {
            format!("Another app took {key} while you were trying it. Close that app, or pick another key in Settings > Shortcuts.")
        });
    }
}

/// Registers the key set aside for Try again; returns it when Windows now refuses.
fn restore_suspended(hwnd: HWND, st: &mut HotkeyState) -> Option<Hotkey> {
    let (slot, bound) = st.suspended.take()?;
    if reg(hwnd, bound.id, bound.key) {
        st.active[slot] = Some(bound);
        None
    } else {
        Some(bound.key)
    }
}
