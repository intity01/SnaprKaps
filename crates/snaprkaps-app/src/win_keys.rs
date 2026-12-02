//! The keyboard hook that takes the Windows capture keys while the user asks SnaprKaps to replace
//! them. It runs on its own thread, which does nothing else: it decides (`snaprkaps-core`'s
//! `KeyFilter`) and posts a message, so typing is never held up by a capture or a dialog.
//! Nothing about the keys is stored or logged. Dropping the value removes the hook.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread::JoinHandle;

use snaprkaps_core::capture_keys::{CaptureKey, KeyFilter, Modifiers, Verdict};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetMessageW, PeekMessageW, PostMessageW,
    PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, MSG,
    PM_NOREMOVE, WH_KEYBOARD_LL, WM_APP, WM_HOTKEY, WM_KEYDOWN, WM_QUIT, WM_SYSKEYDOWN, WM_USER,
};

#[path = "win_keys_own.rs"]
mod own_keys;
pub use own_keys::set as set_own;

/// Posted to the main window: `wparam` is the key's code (see `decode`), `lparam` the window
/// that was in front.
pub const WM_CAPTURE_KEY: u32 = WM_APP + 8;
/// Marks the key SnaprKaps sends itself, so the hook lets it through.
const OWN: usize = 0x534E_4150;
/// A virtual-key code no keyboard has; sending it while the Windows key or Alt is held counts
/// as using that key.
const VK_UNUSED: u16 = 0xE8;

/// While set (a shortcut is being tried), every key passes.
static PAUSED: AtomicBool = AtomicBool::new(false);

pub fn pause(paused: bool) {
    PAUSED.store(paused, Ordering::SeqCst);
}

fn encode(key: CaptureKey) -> usize {
    match key {
        CaptureKey::Bar => 1,
        CaptureKey::ActiveWindow => 2,
        CaptureKey::SaveAllScreens => 3,
        // Delivered as the hotkey it is, never as this message.
        CaptureKey::Own(_) => 0,
    }
}

pub fn decode(code: usize) -> Option<CaptureKey> {
    match code {
        1 => Some(CaptureKey::Bar),
        2 => Some(CaptureKey::ActiveWindow),
        3 => Some(CaptureKey::SaveAllScreens),
        _ => None,
    }
}

struct State {
    owner: HWND,
    filter: KeyFilter,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn held_now() -> Modifiers {
    // SAFETY: plain queries.
    let down = |vk: VIRTUAL_KEY| unsafe { GetAsyncKeyState(i32::from(vk.0)) } < 0;
    Modifiers {
        ctrl: down(VK_CONTROL),
        alt: down(VK_MENU),
        shift: down(VK_SHIFT),
        win: down(VK_LWIN) || down(VK_RWIN),
    }
}

fn send_unused_key() {
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(VK_UNUSED),
                dwFlags: flags,
                dwExtraInfo: OWN,
                ..Default::default()
            },
        },
    };
    let both = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    // SAFETY: two fully initialised keyboard inputs of the size passed.
    let _ = unsafe { SendInput(&both, size_of::<INPUT>() as i32) };
}

/// Lets SnaprKaps bring its overlay to the front for a capture started by a taken key. Windows
/// gives that right to a registered hotkey, but not to a message from a hook; sending a key of
/// our own just before asking does give it.
pub fn claim_foreground() {
    send_unused_key();
}

/// Judges the event; `true` keeps it from everyone else.
fn take(event: &KBDLLHOOKSTRUCT, down: bool) -> bool {
    if event.dwExtraInfo == OWN || PAUSED.load(Ordering::SeqCst) {
        return false;
    }
    STATE.with(|s| {
        let Ok(mut s) = s.try_borrow_mut() else {
            return false;
        };
        let Some(s) = s.as_mut() else { return false };
        let own = own_keys::chords();
        let verdict = s
            .filter
            .feed(event.vkCode, down, event.time, held_now(), &own);
        let Verdict::Take {
            action,
            mask_modifier: mask,
        } = verdict
        else {
            return false;
        };
        if mask {
            send_unused_key();
        }
        if let Some(action) = action {
            let (message, code, front) = match action {
                CaptureKey::Own(slot) => (WM_HOTKEY, own_keys::id(slot), 0),
                // SAFETY: plain query.
                _ => (WM_CAPTURE_KEY, encode(action), unsafe {
                    GetForegroundWindow().0 as isize
                }),
            };
            // SAFETY: posting is thread-safe; a closed window only makes the call fail.
            let _ = unsafe { PostMessageW(Some(s.owner), message, WPARAM(code), LPARAM(front)) };
        }
        true
    })
}

unsafe extern "system" fn on_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: for HC_ACTION, `lp` points to a KBDLLHOOKSTRUCT that lives for this call.
        let event = unsafe { &*(lp.0 as *const KBDLLHOOKSTRUCT) };
        let down = matches!(wp.0 as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        if take(event, down) {
            return LRESULT(1);
        }
    }
    // SAFETY: passing the event on unchanged.
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

/// The running hook thread.
pub struct Takeover {
    thread: u32,
    join: Option<JoinHandle<()>>,
}

impl Takeover {
    /// Starts the thread and installs the hook; capture keys are posted to `owner`.
    pub fn start(owner: HWND) -> Result<Self, String> {
        let raw = owner.0 as isize;
        let (tx, rx) = mpsc::channel();
        let join = std::thread::Builder::new()
            .name("snaprkaps-keys".into())
            .spawn(move || run(raw, &tx))
            .map_err(|e| e.to_string())?;
        let thread = rx
            .recv()
            .map_err(|_| "the keyboard thread stopped while starting".to_string())??;
        PAUSED.store(false, Ordering::SeqCst);
        Ok(Self {
            thread,
            join: Some(join),
        })
    }
}

/// The hook thread: installs the hook, reports the outcome, pumps messages until told to quit.
fn run(owner: isize, ready: &mpsc::Sender<Result<u32, String>>) {
    let mut msg = MSG::default();
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            owner: HWND(owner as *mut core::ffi::c_void),
            filter: KeyFilter::default(),
        });
    });
    // SAFETY: creates this thread's message queue before its id is published; the hook
    // procedure is `extern "system"`, touches this thread's state only, and is removed on this
    // thread, which pumps messages as the hook requires.
    unsafe {
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let module = GetModuleHandleW(None).ok().map(Into::into);
        let hook = match SetWindowsHookExW(WH_KEYBOARD_LL, Some(on_key), module, 0) {
            Ok(hook) => hook,
            Err(e) => {
                let _ = ready.send(Err(e.message()));
                return;
            }
        };
        if ready.send(Ok(GetCurrentThreadId())).is_ok() {
            while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
        }
        let _ = UnhookWindowsHookEx(hook);
    }
}

impl Drop for Takeover {
    fn drop(&mut self) {
        // SAFETY: asks our own thread's message loop to end.
        let asked = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let (Ok(()), Some(join)) = (asked, self.join.take()) {
            let _ = join.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_survives_the_message() {
        for key in [
            CaptureKey::Bar,
            CaptureKey::ActiveWindow,
            CaptureKey::SaveAllScreens,
        ] {
            assert_eq!(decode(encode(key)), Some(key));
        }
        assert_eq!(decode(0), None);
    }
}
