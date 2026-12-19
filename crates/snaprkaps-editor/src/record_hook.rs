//! Reading the keys of a shortcut while it is being recorded.
//!
//! A shortcut that Windows or another app holds never reaches an ordinary window, and SnaprKaps's
//! own would start a capture. So while a shortcut box is waiting, and only while SnaprKaps's
//! settings window is in front, a low-level keyboard hook reads the keys and keeps them from
//! everyone else. It is removed as soon as recording ends. Nothing is stored or logged.

use std::cell::RefCell;
use std::collections::BTreeSet;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, SetWindowsHookExW, UnhookWindowsHookEx, HC_ACTION, HHOOK,
    KBDLLHOOKSTRUCT, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::win::RawKey;

const SHIFT: [u16; 3] = [0x10, 0xA0, 0xA1];
const CTRL: [u16; 3] = [0x11, 0xA2, 0xA3];
const ALT: [u16; 3] = [0x12, 0xA4, 0xA5];
const WIN: [u16; 2] = [0x5B, 0x5C];

fn modifiers() -> impl Iterator<Item = u16> {
    SHIFT.into_iter().chain(CTRL).chain(ALT).chain(WIN)
}

/// Which keys are down, and which presses were kept from other windows.
#[derive(Default)]
struct Keys {
    held: BTreeSet<u16>,
    kept: BTreeSet<u16>,
    pressed: Vec<RawKey>,
}

impl Keys {
    /// Takes in one key event; `ours` says the settings window is in front. Returns whether
    /// the event is kept from everyone else. A release is kept only when its press was, so
    /// no window is left thinking a key is still down.
    fn feed(&mut self, vk: u16, down: bool, ours: bool) -> bool {
        let is_modifier = modifiers().any(|m| m == vk);
        if !down {
            self.held.remove(&vk);
            return self.kept.remove(&vk);
        }
        if is_modifier {
            self.held.insert(vk);
        }
        if !ours {
            return false;
        }
        self.kept.insert(vk);
        if !is_modifier {
            let any = |set: &[u16]| set.iter().any(|k| self.held.contains(k));
            let key = RawKey {
                vk,
                ctrl: any(&CTRL),
                alt: any(&ALT),
                shift: any(&SHIFT),
                win: any(&WIN),
            };
            self.pressed.push(key);
        }
        true
    }
}

#[derive(Default)]
struct State {
    owner: isize,
    keys: Keys,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, `lp` points to a KBDLLHOOKSTRUCT that lives for this call.
        let event = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        // SAFETY: plain query.
        let front = unsafe { GetForegroundWindow() }.0 as isize;
        let kept = STATE.with(|s| {
            s.try_borrow_mut().is_ok_and(|mut s| {
                let ours = front == s.owner;
                s.keys.feed(event.vkCode as u16, down, ours)
            })
        });
        if kept {
            return LRESULT(1);
        }
    }
    // SAFETY: passing the event on unchanged.
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

/// The hook, while a shortcut is being recorded. Lives on the settings window's thread.
#[derive(Default)]
pub struct Recorder(Option<HHOOK>);

impl Recorder {
    /// Installs or removes the hook. If Windows refuses it, the window's own key messages
    /// are still read.
    pub fn sync(&mut self, recording: bool, owner: HWND) {
        if recording == self.0.is_some() {
            return;
        }
        if !recording {
            self.remove();
            return;
        }
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            *s = State {
                owner: owner.0 as isize,
                ..State::default()
            };
            // Modifiers already down when recording starts.
            for vk in modifiers() {
                // SAFETY: plain query.
                if unsafe { GetAsyncKeyState(i32::from(vk)) } < 0 {
                    s.keys.held.insert(vk);
                }
            }
        });
        // SAFETY: the procedure is `extern "system"`, touches only this thread's state, and
        // is removed by `remove` on this thread; this thread pumps messages.
        self.0 = unsafe {
            let module = GetModuleHandleW(None).ok().map(Into::into);
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), module, 0).ok()
        };
    }

    fn remove(&mut self) {
        if let Some(hook) = self.0.take() {
            // SAFETY: removing the hook this value installed.
            let _ = unsafe { UnhookWindowsHookEx(hook) };
        }
    }

    pub fn pending(&self) -> bool {
        STATE.with(|s| !s.borrow().keys.pressed.is_empty())
    }

    /// Keys pressed since the last call.
    pub fn take(&mut self) -> Vec<RawKey> {
        STATE.with(|s| std::mem::take(&mut s.borrow_mut().keys.pressed))
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.remove();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_combination_is_read_with_its_modifiers_and_kept() {
        let mut keys = Keys::default();
        for vk in [0x5B, 0xA0] {
            assert!(keys.feed(vk, true, true));
        }
        assert!(keys.feed(b'S'.into(), true, true));
        let got = keys.pressed.pop().expect("one key");
        assert_eq!((got.vk, got.win, got.shift), (b'S'.into(), true, true));
        assert!(!got.ctrl && !got.alt && keys.pressed.is_empty());
        assert!(keys.feed(0x5B, false, true), "its release is kept too");
    }

    #[test]
    fn keys_for_another_window_pass_through() {
        let mut keys = Keys::default();
        assert!(!keys.feed(0xA2, true, false));
        assert!(!keys.feed(b'C'.into(), true, false));
        assert!(!keys.feed(b'C'.into(), false, false));
        assert!(keys.pressed.is_empty());
    }

    #[test]
    fn a_release_without_a_kept_press_is_passed_on() {
        let mut keys = Keys::default();
        // Space was already down (it opened the recording) when the hook came.
        assert!(!keys.feed(0x20, false, true));
    }
}
