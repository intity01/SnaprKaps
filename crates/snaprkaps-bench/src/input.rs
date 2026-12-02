//! Synthetic keyboard and mouse input.

use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;

static BLOCKED: AtomicBool = AtomicBool::new(false);

/// Clears the `SendInput` UIPI/access-denied flag before a hotkey trigger.
pub fn clear_blocked() {
    BLOCKED.store(false, Ordering::SeqCst);
}

/// Returns true if any `SendInput` call since [`clear_blocked`] was rejected.
pub fn was_blocked() -> bool {
    BLOCKED.load(Ordering::SeqCst)
}

use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

fn key(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                ..Default::default()
            },
        },
    }
}

fn send(inputs: &[INPUT]) {
    // SAFETY: a slice of fully initialised INPUT structs.
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if (sent as usize) < inputs.len() {
        BLOCKED.store(true, Ordering::SeqCst);
    }
}

/// Presses `keys` in order and releases them in reverse, as one atomic batch.
pub fn chord(keys: &[VIRTUAL_KEY]) {
    let mut v: Vec<INPUT> = keys.iter().map(|k| key(*k, false)).collect();
    v.extend(keys.iter().rev().map(|k| key(*k, true)));
    send(&v);
}

pub fn snapr_hotkey() {
    chord(&[VK_CONTROL, VK_MENU, VK_S]);
}

pub fn snipping_tool_hotkey() {
    chord(&[VK_LWIN, VK_SHIFT, VK_S]);
}

pub fn escape() {
    chord(&[VK_ESCAPE]);
}

/// The editor's pen tool key.
pub fn pen_tool() {
    chord(&[VK_P]);
}

fn mouse(x: i32, y: i32, flags: MOUSE_EVENT_FLAGS) -> INPUT {
    // SAFETY: plain metric queries.
    let (vx, vy, vw, vh) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(2),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(2),
        )
    };
    let nx = ((x - vx) as i64 * 65535 / (vw - 1) as i64) as i32;
    let ny = ((y - vy) as i64 * 65535 / (vh - 1) as i64) as i32;
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: nx,
                dy: ny,
                dwFlags: flags | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK | MOUSEEVENTF_MOVE,
                ..Default::default()
            },
        },
    }
}

/// Presses at `from`, moves in `steps` steps `step_ms` apart, and returns just before
/// releasing at `to`, so the caller can time the release precisely.
pub fn drag_to_release(from: (i32, i32), to: (i32, i32), steps: i32, step_ms: u64) {
    send(&[mouse(from.0, from.1, MOUSE_EVENT_FLAGS(0))]);
    sleep(Duration::from_millis(step_ms));
    send(&[mouse(from.0, from.1, MOUSEEVENTF_LEFTDOWN)]);
    for i in 1..=steps {
        sleep(Duration::from_millis(step_ms));
        let x = from.0 + (to.0 - from.0) * i / steps;
        let y = from.1 + (to.1 - from.1) * i / steps;
        send(&[mouse(x, y, MOUSE_EVENT_FLAGS(0))]);
    }
    sleep(Duration::from_millis(step_ms));
}

/// Like [`drag_to_release`], but paced by the clock instead of `sleep` (which Windows may
/// round up to ~15.6 ms): one move every `step`, like a 1000 Hz mouse at `step` = 1 ms.
/// Returns the longest time between two moves actually sent, in ms.
pub fn drag_paced(from: (i32, i32), to: (i32, i32), steps: i32, step: Duration) -> f64 {
    send(&[mouse(from.0, from.1, MOUSE_EVENT_FLAGS(0))]);
    sleep(Duration::from_millis(10));
    send(&[mouse(from.0, from.1, MOUSEEVENTF_LEFTDOWN)]);
    let start = std::time::Instant::now();
    let mut last = start;
    let mut longest = Duration::ZERO;
    for i in 1..=steps {
        let due = start + step * i as u32;
        while std::time::Instant::now() < due {
            std::hint::spin_loop();
        }
        let x = from.0 + (to.0 - from.0) * i / steps;
        let y = from.1 + (to.1 - from.1) * i / steps;
        send(&[mouse(x, y, MOUSE_EVENT_FLAGS(0))]);
        let now = std::time::Instant::now();
        longest = longest.max(now - last);
        last = now;
    }
    sleep(Duration::from_millis(10));
    longest.as_secs_f64() * 1000.0
}

/// Moves the pointer to `at` without pressing anything.
pub fn move_to(at: (i32, i32)) {
    send(&[mouse(at.0, at.1, MOUSE_EVENT_FLAGS(0))]);
    sleep(Duration::from_millis(30));
}

/// Moves to `at` and presses the left button, leaving [`release`] to the caller to time.
pub fn press(at: (i32, i32)) {
    move_to(at);
    send(&[mouse(at.0, at.1, MOUSEEVENTF_LEFTDOWN)]);
    sleep(Duration::from_millis(30));
}

pub fn release(at: (i32, i32)) {
    send(&[mouse(at.0, at.1, MOUSEEVENTF_LEFTUP)]);
}

/// Moves to `at`, then presses and releases the left button there.
pub fn click(at: (i32, i32)) {
    send(&[mouse(at.0, at.1, MOUSE_EVENT_FLAGS(0))]);
    sleep(Duration::from_millis(30));
    send(&[mouse(at.0, at.1, MOUSEEVENTF_LEFTDOWN)]);
    sleep(Duration::from_millis(30));
    send(&[mouse(at.0, at.1, MOUSEEVENTF_LEFTUP)]);
}
