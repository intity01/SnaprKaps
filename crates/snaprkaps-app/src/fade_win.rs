//! Shared subtle micro-rise and opacity tween for floating GDI windows (Toast & Setup Bar).
//!
//! Uses `SetLayeredWindowAttributes(LWA_ALPHA)` while keeping standard `WM_PAINT` intact, and
//! snaps to resting position before showing so there is never a 1-frame offset flash.

use std::time::Instant;

use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    KillTimer, SetLayeredWindowAttributes, SetTimer, SetWindowPos, ShowWindow, HWND_TOPMOST,
    LWA_ALPHA, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE,
};

const START_ALPHA: f32 = 0.24;
const TICK_MS: u32 = 15;

/// Computes `(alpha_0_to_1, y_offset_fraction, done)` for quadratic ease-out/in fades.
pub fn step(elapsed_ms: f32, dur_ms: f32, entering: bool) -> (f32, f32, bool) {
    let raw = if dur_ms <= 0.0 {
        1.0
    } else {
        (elapsed_ms / dur_ms).clamp(0.0, 1.0)
    };
    let done = raw >= 1.0;
    let eased = 1.0 - (1.0 - raw) * (1.0 - raw);
    if entering {
        let alpha = START_ALPHA + (1.0 - START_ALPHA) * eased;
        let offset_frac = 1.0 - eased;
        (alpha, offset_frac, done)
    } else {
        let alpha = 1.0 - eased;
        (alpha, 0.0, done)
    }
}

pub struct WinFade {
    entering: bool,
    start: Instant,
    dur_ms: f32,
    rest_x: i32,
    rest_y: i32,
    rise_px: i32,
}

impl WinFade {
    /// Positions `hwnd` at `(rest_x, rest_y + rise_px)`, sets initial alpha, then shows `hwnd`
    /// cleanly without taking focus.
    pub fn start_enter(
        hwnd: HWND,
        timer_id: usize,
        rect: RECT,
        rise_px: i32,
        dur_ms: f32,
        animate: bool,
    ) -> Option<Self> {
        let (rest_x, rest_y, width, height) = (
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
        );
        if !animate || dur_ms <= 0.0 {
            // SAFETY: positioning and showing our own topmost layered popup without activation.
            unsafe {
                let _ = KillTimer(Some(hwnd), timer_id);
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    rest_x,
                    rest_y,
                    width,
                    height,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
            return None;
        }
        let init_alpha = (START_ALPHA * 255.0).round() as u8;
        // SAFETY: positioning + initial alpha BEFORE showing avoids any 1-frame flash.
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                rest_x,
                rest_y + rise_px,
                width,
                height,
                SWP_NOACTIVATE,
            );
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), init_alpha, LWA_ALPHA);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                rest_x,
                rest_y + rise_px,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            SetTimer(Some(hwnd), timer_id, TICK_MS, None);
        }
        Some(Self {
            entering: true,
            start: Instant::now(),
            dur_ms,
            rest_x,
            rest_y,
            rise_px,
        })
    }

    pub fn is_exiting(&self) -> bool {
        !self.entering
    }

    /// Starts fade-out or immediately hides if `!animate`. Returns `None` if already hidden.
    pub fn start_exit(hwnd: HWND, timer_id: usize, dur_ms: f32, animate: bool) -> Option<Self> {
        if !animate || dur_ms <= 0.0 {
            // SAFETY: hiding our own layered window.
            unsafe {
                let _ = KillTimer(Some(hwnd), timer_id);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            return None;
        }
        // SAFETY: starting fade-out timer on our own live window.
        unsafe { SetTimer(Some(hwnd), timer_id, TICK_MS, None) };
        Some(Self {
            entering: false,
            start: Instant::now(),
            dur_ms,
            rest_x: 0,
            rest_y: 0,
            rise_px: 0,
        })
    }

    /// Advances the fade; returns `Some(entering)` once complete.
    pub fn tick(&self, hwnd: HWND, timer_id: usize) -> Option<bool> {
        let elapsed = self.start.elapsed().as_secs_f32() * 1000.0;
        let (alpha, frac, done) = step(elapsed, self.dur_ms, self.entering);
        let byte = (alpha * 255.0).round().clamp(0.0, 255.0) as u8;
        // SAFETY: updating alpha & position of our own live window.
        unsafe {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), byte, LWA_ALPHA);
            if self.entering && self.rise_px != 0 {
                let y = self.rest_y + (self.rise_px as f32 * frac).round() as i32;
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    self.rest_x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            if done {
                let _ = KillTimer(Some(hwnd), timer_id);
            }
        }
        done.then_some(self.entering)
    }

    /// Immediately restores opacity to `255` (and resting Y if entering) and stops the fade timer.
    pub fn snap_opaque(self, hwnd: HWND, timer_id: usize) {
        // SAFETY: restoring our own window's opacity/position cleanly.
        unsafe {
            let _ = KillTimer(Some(hwnd), timer_id);
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            if self.entering && self.rise_px != 0 {
                let _ = SetWindowPos(
                    hwnd,
                    Some(HWND_TOPMOST),
                    self.rest_x,
                    self.rest_y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

pub fn cancel_timer_and_opaque(hwnd: HWND, timer_id: usize) {
    // SAFETY: cancelling timer and resetting alpha on our own window.
    unsafe {
        let _ = KillTimer(Some(hwnd), timer_id);
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_and_exit_progress_monotonically_and_settle() {
        let (a0, y0, d0) = step(0.0, 120.0, true);
        let (a1, y1, d1) = step(60.0, 120.0, true);
        let (a2, y2, d2) = step(120.0, 120.0, true);
        assert!(!d0 && !d1 && d2);
        assert!(a0 > 0.2 && a0 < a1 && (a2 - 1.0).abs() < 1e-5);
        assert!((y0 - 1.0).abs() < 1e-5 && y1 < 0.5 && y2 == 0.0);

        let (e0, _, ed0) = step(0.0, 90.0, false);
        let (e1, _, ed1) = step(90.0, 90.0, false);
        assert!(!ed0 && ed1);
        assert!((e0 - 1.0).abs() < 1e-5 && e1 == 0.0);
    }
}
