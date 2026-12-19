//! The visible top-level windows a click can capture, topmost first, in physical pixels.

use snaprkaps_core::Rect;
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowRect, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TRANSPARENT,
};
use windows_core::BOOL;

/// Desktop background windows: pointing at them should pick the monitor, not a window.
const DESKTOP_CLASSES: [&str; 2] = ["Progman", "WorkerW"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisibleWindow {
    pub hwnd: isize,
    pub rect: Rect,
    pub title: String,
}

struct Walk {
    skip_pid: u32,
    out: Vec<VisibleWindow>,
}

/// Visible, non-minimised, non-cloaked top-level windows in z-order (topmost first), except
/// those of process `skip_pid` (SnaprKaps itself), click-through windows and the desktop.
/// Bounds are the DWM extended frame (the visible frame, without the drop shadow).
pub fn visible_windows_with_hwnd(skip_pid: u32) -> Vec<VisibleWindow> {
    let mut walk = Walk {
        skip_pid,
        out: Vec::new(),
    };
    // SAFETY: the callback only runs during this call, and `walk` outlives it.
    unsafe {
        let _ = EnumWindows(Some(on_window), LPARAM(&mut walk as *mut Walk as isize));
    }
    walk.out
}

/// Bounds of [`visible_windows_with_hwnd`] in z-order.
pub fn visible_windows(skip_pid: u32) -> Vec<Rect> {
    visible_windows_with_hwnd(skip_pid)
        .into_iter()
        .map(|w| w.rect)
        .collect()
}

unsafe extern "system" fn on_window(hwnd: HWND, data: LPARAM) -> BOOL {
    // SAFETY: `data` is the `&mut Walk` passed by `visible_windows_with_hwnd`, alive for the enumeration.
    let walk = unsafe { &mut *(data.0 as *mut Walk) };
    if let Some(win) = pickable(hwnd, walk.skip_pid) {
        walk.out.push(win);
    }
    true.into()
}

fn pickable(hwnd: HWND, skip_pid: u32) -> Option<VisibleWindow> {
    // SAFETY: plain queries on a window handle from EnumWindows; out pointers are live locals
    // of the right size.
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == skip_pid {
            return None;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if ex & WS_EX_TRANSPARENT.0 != 0 {
            return None;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut _,
            size_of::<u32>() as u32,
        );
        if cloaked != 0 {
            return None;
        }
        let mut class = [0u16; 32];
        let n = GetClassNameW(hwnd, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        if DESKTOP_CLASSES.contains(&class.as_str()) {
            return None;
        }
        let mut r = RECT::default();
        let dwm = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size_of::<RECT>() as u32,
        );
        if dwm.is_err() && GetWindowRect(hwnd, &mut r).is_err() {
            return None;
        }
        let mut title_buf = [0u16; 128];
        let tlen = GetWindowTextW(hwnd, &mut title_buf).max(0) as usize;
        let title = String::from_utf16_lossy(&title_buf[..tlen])
            .trim()
            .to_string();
        (r.right > r.left && r.bottom > r.top).then(|| VisibleWindow {
            hwnd: hwnd.0 as isize,
            rect: Rect::new(r.left, r.top, r.right, r.bottom),
            title,
        })
    }
}
