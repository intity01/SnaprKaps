//! The windows of the recording bar: no surface of their own (Composition fills them), never
//! taking focus, never in a capture.

use std::sync::Once;

use snaprkaps_core::Rect;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, Result};

use super::bar_proc::wndproc;

/// A window that goes away with this value.
pub struct Win(pub HWND);

fn ensure_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: static class registration.
        unsafe {
            if let Ok(inst) = GetModuleHandleW(None) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(wndproc),
                    hInstance: inst.into(),
                    hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                    lpszClassName: w!("SnaprKaps.rec.bar"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
        }
    });
}

impl Win {
    /// A hidden window at `at`. With `through`, the mouse does not see it.
    pub fn new(at: Rect, through: bool) -> Result<Self> {
        ensure_class();
        let mut ex =
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_NOREDIRECTIONBITMAP;
        if through {
            ex |= WS_EX_LAYERED | WS_EX_TRANSPARENT;
        }
        // SAFETY: creating our own window; it is destroyed with this value.
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None)?.into();
            CreateWindowExW(
                ex,
                w!("SnaprKaps.rec.bar"),
                w!("SnaprKaps Recorder"),
                WS_POPUP,
                at.left,
                at.top,
                at.width(),
                at.height(),
                None,
                None,
                Some(inst),
                None,
            )?
        };
        crate::host::exclude_from_capture(hwnd);
        Ok(Self(hwnd))
    }

    pub fn show(&self) {
        // SAFETY: shows our own window without activating it.
        let _ = unsafe { ShowWindow(self.0, SW_SHOWNOACTIVATE) };
    }

    pub fn place(&self, at: Rect) {
        let flags = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW;
        // SAFETY: moves our own window.
        unsafe {
            let (w, h) = (at.width(), at.height());
            let _ = SetWindowPos(self.0, None, at.left, at.top, w, h, flags);
        }
    }

    /// Puts it over every other topmost window.
    pub fn raise(&self) {
        let flags = SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE;
        // SAFETY: changes only the order of our own window.
        unsafe {
            let _ = SetWindowPos(self.0, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
        }
    }

    pub fn rect(&self) -> Rect {
        let mut r = RECT::default();
        // SAFETY: plain query on our own window.
        let _ = unsafe { GetWindowRect(self.0, &mut r) };
        Rect::new(r.left, r.top, r.right, r.bottom)
    }
}

impl Drop for Win {
    fn drop(&mut self) {
        // SAFETY: destroys our own window on the thread that made it.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}
