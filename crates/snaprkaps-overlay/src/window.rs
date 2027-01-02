//! The overlay's Win32 window: class, placement and the window procedure.

use std::cell::{Cell, RefCell};

use snaprkaps_core::{Point, Rect, SelectionEvent};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, ReleaseCapture, SetCapture, SetFocus, VK_CONTROL, VK_F4, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, Result};

const CLASS: windows_core::PCWSTR = w!("SnaprKaps.overlay");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayEvent {
    Selection(SelectionEvent),
    RightClick(Point),
    Key {
        vk: u32,
        ctrl: bool,
        alt: bool,
        shift: bool,
        win: bool,
    },
    /// A fade is running: draw another frame.
    Tick,
    /// A monitor was added, removed, moved or rescaled while the overlay was up.
    DisplayChanged,
}

thread_local! {
    static EVENTS: RefCell<Vec<OverlayEvent>> = const { RefCell::new(Vec::new()) };
    static OVER_BAR: Cell<bool> = const { Cell::new(false) };
    /// When the oldest mouse input not yet drawn arrived, to measure input-to-screen time.
    static INPUT_AT: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
}

/// Takes the arrival time of the oldest mouse input since the last frame.
pub fn take_input_at() -> Option<std::time::Instant> {
    INPUT_AT.with(Cell::take)
}

fn mark_input() {
    INPUT_AT.with(|c| {
        if c.get().is_none() {
            c.set(Some(std::time::Instant::now()));
        }
    });
}

pub fn set_bar_cursor(over_bar: bool) {
    OVER_BAR.with(|c| c.set(over_bar));
}

fn push(e: OverlayEvent) {
    EVENTS.with(|q| q.borrow_mut().push(e));
}

pub fn take_events() -> Vec<OverlayEvent> {
    EVENTS.with(|q| std::mem::take(&mut *q.borrow_mut()))
}

pub fn create() -> Result<HWND> {
    // SAFETY: standard class registration and window creation with static strings; the window
    // procedure below is `extern "system"` and only touches thread-local state.
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_CROSS)?,
            lpszClassName: CLASS,
            ..Default::default()
        };
        RegisterClassExW(&class);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP,
            CLASS,
            w!("SnaprKaps"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(instance),
            None,
        )?;
        // Keep our own overlay out of every screen capture, ours included.
        #[cfg(not(feature = "record-demo"))]
        let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
        Ok(hwnd)
    }
}

/// Moves and sizes the (hidden) window to cover `bounds` (physical pixels).
pub fn cover(hwnd: HWND, b: Rect) {
    // SAFETY: `hwnd` is our live overlay window.
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            b.left,
            b.top,
            b.width(),
            b.height(),
            SWP_NOACTIVATE,
        )
    };
}

/// Starts or stops the per-refresh frame ticks used while a fade is running.
pub fn set_ticking(hwnd: HWND, on: bool) {
    crate::ticker::set(hwnd, on);
}

pub fn show_inactive(hwnd: HWND) {
    // SAFETY: `hwnd` is our live overlay window.
    let _ = unsafe { ShowWindow(hwnd, SW_SHOWNA) };
}

pub fn activate(hwnd: HWND) {
    // SAFETY: `hwnd` is our live overlay window. The hotkey gave this process the right to
    // take the foreground, which the overlay needs to receive Esc.
    unsafe {
        let _ = SetForegroundWindow(hwnd);
        let _ = SetFocus(Some(hwnd));
    }
}

pub fn hide(hwnd: HWND) {
    set_ticking(hwnd, false);
    // SAFETY: `hwnd` is our live overlay window.
    unsafe {
        let _ = ReleaseCapture();
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}

pub fn is_visible(hwnd: HWND) -> bool {
    // SAFETY: read-only query on our window.
    unsafe { IsWindowVisible(hwnd) }.as_bool()
}

/// Reports the pointer where it is: Shift changes the region even while the mouse is still.
fn push_pointer() {
    let mut p = POINT::default();
    // SAFETY: plain query with a valid out pointer.
    if unsafe { GetCursorPos(&mut p) }.is_ok() {
        let at = Point::new(p.x, p.y);
        push(OverlayEvent::Selection(SelectionEvent::Move(at)));
    }
}

/// Client coordinates in `lparam` to virtual-desktop coordinates (physical pixels).
fn screen_point(hwnd: HWND, lparam: LPARAM) -> Point {
    let x = (lparam.0 & 0xFFFF) as u16 as i16 as i32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as u16 as i16 as i32;
    let mut p = POINT { x, y };
    // SAFETY: `p` is a live local; `hwnd` is our window.
    let _ = unsafe { ClientToScreen(hwnd, &mut p) };
    Point::new(p.x, p.y)
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    use OverlayEvent::Selection as Sel;
    match msg {
        WM_LBUTTONDOWN => {
            // SAFETY: capturing the mouse for our own window during a drag.
            unsafe { SetCapture(hwnd) };
            push(Sel(SelectionEvent::Down(screen_point(hwnd, lparam))));
        }
        WM_MOUSEMOVE => {
            mark_input();
            push(Sel(SelectionEvent::Move(screen_point(hwnd, lparam))));
        }
        WM_LBUTTONUP => {
            // SAFETY: releases the capture taken on button down.
            let _ = unsafe { ReleaseCapture() };
            push(Sel(SelectionEvent::Up(screen_point(hwnd, lparam))));
        }
        WM_RBUTTONDOWN => push(OverlayEvent::RightClick(screen_point(hwnd, lparam))),
        // Alt combinations and F10 arrive as system keys; bar shortcuts may use them.
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            if wparam.0 == VK_SHIFT.0 as usize {
                push_pointer();
            }
            // SAFETY: plain GetKeyState modifier queries.
            let down = |vk: u16| unsafe { GetKeyState(vk as i32) } < 0;
            push(OverlayEvent::Key {
                vk: (wparam.0 & 0xFFFF) as u32,
                ctrl: down(VK_CONTROL.0),
                alt: down(VK_MENU.0),
                shift: down(VK_SHIFT.0),
                win: down(VK_LWIN.0) || down(VK_RWIN.0),
            });
            // Alt+F4 keeps its meaning; the other system keys must not open a menu or beep.
            if msg == WM_SYSKEYDOWN && wparam.0 != VK_F4.0 as usize {
                return LRESULT(0);
            }
        }
        WM_KEYUP | WM_SYSKEYUP if wparam.0 == VK_SHIFT.0 as usize => push_pointer(),
        WM_SYSCHAR => return LRESULT(0),
        WM_SYSCOMMAND if (wparam.0 as u32 & 0xFFF0) == SC_KEYMENU => return LRESULT(0),
        WM_ACTIVATE if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && is_visible(hwnd) => {
            push(Sel(SelectionEvent::Cancel))
        }
        crate::ticker::WM_TICK => {
            crate::ticker::delivered();
            push(OverlayEvent::Tick);
        }
        WM_DISPLAYCHANGE => push(OverlayEvent::DisplayChanged),
        // We place the window in physical pixels ourselves; ignore the DPI resize suggestion.
        WM_DPICHANGED => return LRESULT(0),
        WM_SETCURSOR => {
            let cursor_id = if OVER_BAR.with(|c| c.get()) {
                IDC_ARROW
            } else {
                IDC_CROSS
            };
            // SAFETY: loading a stock cursor.
            if let Ok(c) = unsafe { LoadCursorW(None, cursor_id) } {
                // SAFETY: setting a stock cursor.
                unsafe { SetCursor(Some(c)) };
            }
            return LRESULT(1);
        }
        _ => {}
    }
    // SAFETY: default handling for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
#[path = "window_tests.rs"]
mod tests;
