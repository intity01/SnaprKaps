//! What the overlay window reports for a key, without showing it.

use super::*;

/// The pointer positions reported after sending `msg` for the key `vk`.
fn moves(hwnd: HWND, msg: u32, vk: u16) -> usize {
    take_events();
    // SAFETY: our own live window, on the thread that made it.
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(vk as usize)), Some(LPARAM(0))) };
    let moved = |e: &OverlayEvent| matches!(e, OverlayEvent::Selection(SelectionEvent::Move(_)));
    take_events().iter().filter(|e| moved(e)).count()
}

#[test]
fn shift_reports_the_pointer_while_the_mouse_is_still() {
    let hwnd = create().expect("window");
    assert_eq!(moves(hwnd, WM_KEYDOWN, VK_SHIFT.0), 1, "pressed");
    assert_eq!(moves(hwnd, WM_KEYUP, VK_SHIFT.0), 1, "let go");
    assert_eq!(moves(hwnd, WM_KEYDOWN, VK_CONTROL.0), 0, "another key");
    assert_eq!(moves(hwnd, WM_KEYUP, VK_CONTROL.0), 0, "another key let go");
    // SAFETY: our own window, no longer used.
    unsafe { DestroyWindow(hwnd) }.expect("destroyed");
}
