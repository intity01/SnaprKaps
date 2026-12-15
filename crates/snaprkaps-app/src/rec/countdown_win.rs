//! The 3-2-1 badge shown centred on the target before recording starts. It is excluded from
//! capture, and a click on it starts recording at once.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Once;

use snaprkaps_core::Rect;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

use super::bar_gdi::{draw_text, fill_solid, ACCENT_YELLOW, BG_SURFACE};
use super::bar_layout::{scale_px, BarCmd};

/// Countdown length in seconds (Settings > Record > Countdown: 0 = off, 3 or 5).
static COUNTDOWN_S: AtomicU32 = AtomicU32::new(3);

/// Sets the countdown length for the next recordings.
pub fn set_countdown_seconds(s: u32) {
    COUNTDOWN_S.store(s.min(9), Ordering::Relaxed);
}

/// The countdown length in seconds.
pub fn countdown_seconds() -> u32 {
    COUNTDOWN_S.load(Ordering::Relaxed)
}

/// The digit to show `elapsed_ms` into the countdown, or `None` once it has run out.
pub fn countdown_digit(elapsed_ms: u64) -> Option<u32> {
    digit_for(u64::from(countdown_seconds()) * 1000, elapsed_ms)
}

fn digit_for(total_ms: u64, elapsed_ms: u64) -> Option<u32> {
    (elapsed_ms < total_ms).then(|| ((total_ms - elapsed_ms).div_ceil(1000)) as u32)
}

thread_local! {
    static DIGIT: Cell<u32> = const { Cell::new(3) };
    static TARGET: Cell<(isize, u32)> = const { Cell::new((0, 0)) };
}

fn ensure_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // SAFETY: static class registration for the countdown badge.
        unsafe {
            if let Ok(inst) = GetModuleHandleW(None) {
                let wc = WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    lpfnWndProc: Some(wndproc),
                    hInstance: inst.into(),
                    hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                    lpszClassName: w!("SnaprKaps.rec.countdown"),
                    ..Default::default()
                };
                RegisterClassExW(&wc);
            }
        }
    });
}

pub struct CountdownWin {
    hwnd: HWND,
}

impl CountdownWin {
    /// Shows the badge centred on `target` with the first digit.
    pub fn show(owner: HWND, cmd_msg: u32, target: Rect, dpi: u32) -> Option<Self> {
        ensure_class();
        let size = scale_px(132, dpi);
        let x = target.left + (target.width() - size) / 2;
        let y = target.top + (target.height() - size) / 2;
        DIGIT.with(|d| d.set(3));
        TARGET.with(|t| t.set((owner.0 as isize, cmd_msg)));
        // SAFETY: creating, shaping and showing our own non-activating topmost popup.
        let hwnd = unsafe {
            let inst = GetModuleHandleW(None).ok()?.into();
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("SnaprKaps.rec.countdown"),
                w!("SnaprKaps Countdown"),
                WS_POPUP,
                x,
                y,
                size,
                size,
                None,
                None,
                Some(inst),
                None,
            )
            .ok()?;
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 235, LWA_ALPHA);
            let radius = scale_px(28, dpi);
            let rgn = CreateRoundRectRgn(0, 0, size + 1, size + 1, radius, radius);
            // The system owns the region after SetWindowRgn.
            let _ = SetWindowRgn(hwnd, Some(rgn), false);
            hwnd
        };
        crate::host::exclude_from_capture(hwnd);
        // SAFETY: showing our own window without activating it.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        Some(Self { hwnd })
    }

    /// Updates the digit, repainting only when it changes.
    pub fn set_digit(&self, digit: u32) {
        if DIGIT.with(|d| d.replace(digit)) != digit {
            // SAFETY: invalidating our own live window.
            let _ = unsafe { InvalidateRect(Some(self.hwnd), None, false) };
        }
    }
}

impl Drop for CountdownWin {
    fn drop(&mut self) {
        // SAFETY: destroying our own window on the UI thread that created it.
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let mut rc = RECT::default();
            // SAFETY: painting our own window between BeginPaint and EndPaint.
            unsafe {
                let hdc = BeginPaint(hwnd, &mut ps);
                let _ = GetClientRect(hwnd, &mut rc);
                fill_solid(hdc, rc, BG_SURFACE);
                SetBkMode(hdc, TRANSPARENT);
                let digit = DIGIT.with(Cell::get).to_string();
                let px = (rc.bottom - rc.top) * 6 / 10;
                draw_text(hdc, &digit, &mut rc, px, 700, ACCENT_YELLOW, "Segoe UI");
                let _ = EndPaint(hwnd, &ps);
            }
        }
        WM_LBUTTONUP => {
            let (owner, cmd_msg) = TARGET.with(Cell::get);
            let owner = HWND(owner as *mut _);
            // SAFETY: posting the start command to the main UI window.
            let _ = unsafe {
                PostMessageW(
                    Some(owner),
                    cmd_msg,
                    WPARAM(BarCmd::Start.encode()),
                    LPARAM(0),
                )
            };
        }
        // SAFETY: default handling for everything else.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::{countdown_digit, digit_for};

    #[test]
    fn counts_three_two_one_then_ends() {
        assert_eq!(countdown_digit(0), Some(3));
        assert_eq!(countdown_digit(999), Some(3));
        assert_eq!(countdown_digit(1000), Some(2));
        assert_eq!(countdown_digit(2001), Some(1));
        assert_eq!(countdown_digit(2999), Some(1));
        assert_eq!(countdown_digit(3000), None);
    }

    #[test]
    fn countdown_length_follows_the_setting() {
        assert_eq!(digit_for(5000, 0), Some(5));
        assert_eq!(digit_for(5000, 4999), Some(1));
        assert_eq!(digit_for(0, 0), None, "off starts at once");
    }
}
