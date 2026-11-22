//! The overlay's Win32 window: class, placement and the window procedure.

use std::cell::RefCell;

use snapr_core::{Point, Rect, SelectionEvent};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, SetFocus, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, Result};

const CLASS: windows_core::PCWSTR = w!("snapr.overlay");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayEvent {
    Selection(SelectionEvent),
    /// A monitor was added, removed, moved or rescaled while the overlay was up.
    DisplayChanged,
}

thread_local! {
    static EVENTS: RefCell<Vec<OverlayEvent>> = const { RefCell::new(Vec::new()) };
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
            w!("snapr"),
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
        WM_MOUSEMOVE => push(Sel(SelectionEvent::Move(screen_point(hwnd, lparam)))),
        WM_LBUTTONUP => {
            // SAFETY: releases the capture taken on button down.
            let _ = unsafe { ReleaseCapture() };
            push(Sel(SelectionEvent::Up(screen_point(hwnd, lparam))));
        }
        WM_RBUTTONDOWN => push(Sel(SelectionEvent::Cancel)),
        WM_KEYDOWN if wparam.0 == VK_ESCAPE.0 as usize => push(Sel(SelectionEvent::Cancel)),
        WM_ACTIVATE if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE && is_visible(hwnd) => {
            push(Sel(SelectionEvent::Cancel))
        }
        WM_DISPLAYCHANGE => push(OverlayEvent::DisplayChanged),
        // We place the window in physical pixels ourselves; ignore the DPI resize suggestion.
        WM_DPICHANGED => return LRESULT(0),
        WM_SETCURSOR => {
            // SAFETY: loading a stock cursor.
            if let Ok(c) = unsafe { LoadCursorW(None, IDC_CROSS) } {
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
