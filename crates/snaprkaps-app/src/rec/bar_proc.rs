//! Window procedure of the recording bar and its panel: pointing, clicking, dragging.

use std::cell::Cell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ValidateRect;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::bar_cmd::BarCmd;
use super::bar_state::Bar;
use super::bar_win::{BAR, CMD_TICK, MOVE_TIMER, TICK_TIMER};

const MK_LBUTTON: usize = 1;
const WM_MOUSELEAVE: u32 = 0x02A3;
/// The glass follows the pointer this often at most.
const MOVE_PACE: Duration = Duration::from_millis(16);

thread_local! {
    static MOVED: Cell<Option<Instant>> = const { Cell::new(None) };
}

fn point(lparam: LPARAM) -> (i32, i32) {
    (
        i32::from((lparam.0 & 0xFFFF) as u16 as i16),
        i32::from(((lparam.0 >> 16) & 0xFFFF) as u16 as i16),
    )
}

/// Runs `body` on the bar. Messages that arrive while the bar itself works are let go.
fn with<T>(body: impl FnOnce(&mut Bar) -> Option<T>) -> Option<T> {
    BAR.with(|b| body(b.try_borrow_mut().ok()?.as_mut()?))
}

/// Asks the app for `raw`, after the bar is free again.
fn send(target: Option<(HWND, u32)>, raw: usize) {
    if let Some((owner, msg)) = target {
        // SAFETY: posting to the app's own window.
        let _ = unsafe { PostMessageW(Some(owner), msg, WPARAM(raw), LPARAM(0)) };
    }
}

pub(super) extern "system" fn wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        // Composition shows the content; there is nothing to paint.
        // SAFETY: our own window.
        WM_PAINT => unsafe {
            let _ = ValidateRect(Some(hwnd), None);
        },
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEMOVE => on_move(hwnd, wparam.0 & MK_LBUTTON != 0, lparam),
        WM_MOUSELEAVE => {
            with(|b| {
                let p = b.plate(hwnd)?;
                p.motion.point(None, &p.sheet, Instant::now());
                b.step();
                Some(())
            });
        }
        WM_LBUTTONDOWN => on_down(hwnd, lparam),
        WM_LBUTTONUP => on_up(hwnd, lparam),
        WM_CAPTURECHANGED => {
            with(|b| {
                b.drag = None;
                Some(())
            });
        }
        WM_RBUTTONUP => {
            let asked = with(|b| {
                let to = (b.owner, b.cmd_msg);
                Some((to, part(b, hwnd, lparam)?.1?))
            });
            if let Some((to, cmd)) = asked {
                send(Some(to), cmd.encode());
            }
        }
        WM_TIMER if wparam.0 == MOVE_TIMER => {
            with(|b| {
                b.step();
                Some(())
            });
        }
        WM_TIMER if wparam.0 == TICK_TIMER => {
            let to = with(|b| {
                if b.drag.is_none() {
                    b.mend();
                }
                Some((b.owner, b.cmd_msg))
            });
            send(to, CMD_TICK);
        }
        // SAFETY: default handling for everything else.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

/// The commands of the part under the pointer: for a click, and for a right click.
fn part(b: &mut Bar, hwnd: HWND, lparam: LPARAM) -> Option<(usize, Option<BarCmd>, BarCmd)> {
    let (x, y) = point(lparam);
    let p = b.plate(hwnd)?;
    let i = p.sheet.hit(p.at(x, y, Instant::now()))?;
    let part = p.sheet.parts.get(i)?;
    Some((i, part.more, part.cmd?))
}

fn on_move(hwnd: HWND, held: bool, lparam: LPARAM) {
    let (x, y) = point(lparam);
    with(|b| {
        // The button can come up without a word, when the bar was busy.
        b.drag = b.drag.filter(|_| held);
        if let Some((dx, dy)) = b.drag {
            let mut at = POINT::default();
            // SAFETY: plain query with a live out-pointer.
            unsafe { GetCursorPos(&mut at) }.ok()?;
            b.move_to(at.x + dx, at.y + dy);
            return Some(());
        }
        let now = Instant::now();
        let p = b.plate(hwnd)?;
        let at = p.at(x, y, now);
        p.motion.point(Some(at), &p.sheet, now);
        // A mouse reports far more often than the screen shows anything.
        let since = now.saturating_duration_since(MOVED.get().unwrap_or(now - MOVE_PACE));
        if since >= MOVE_PACE {
            MOVED.set(Some(now));
            b.step();
        } else {
            let rest = (MOVE_PACE - since).as_millis() as u32 + 1;
            // SAFETY: a timer on our own window; the next step sets it anew.
            unsafe { SetTimer(Some(b.bar.win.0), MOVE_TIMER, rest, None) };
        }
        Some(())
    });
    let mut leave = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE,
        hwndTrack: hwnd,
        dwHoverTime: 0,
    };
    // SAFETY: live struct for this window.
    let _ = unsafe { TrackMouseEvent(&mut leave) };
}

fn on_down(hwnd: HWND, lparam: LPARAM) {
    // SAFETY: the mouse goes on reporting to our own window until the button is up.
    unsafe { SetCapture(hwnd) };
    with(|b| {
        let hit = part(b, hwnd, lparam).map(|(i, ..)| i);
        let on_bar = hwnd == b.bar.win.0;
        let p = b.plate(hwnd)?;
        if let Some(i) = hit {
            p.motion.press(i, Instant::now());
        } else if on_bar {
            let mut at = POINT::default();
            // SAFETY: plain query with a live out-pointer.
            unsafe { GetCursorPos(&mut at) }.ok()?;
            b.drag = Some((b.bar.centre.at - at.x, b.bar.top - at.y));
        }
        b.step();
        Some(())
    });
}

fn on_up(hwnd: HWND, lparam: LPARAM) {
    let asked = with(|b| {
        if b.drag.take().is_some() {
            b.mend();
            return None;
        }
        let hit = part(b, hwnd, lparam);
        let p = b.plate(hwnd)?;
        let held = p.motion.release(Instant::now());
        b.step();
        let (i, _, cmd) = hit?;
        (held == Some(i)).then_some(((b.owner, b.cmd_msg), cmd))
    });
    // SAFETY: ends the capture taken in `on_down`.
    let _ = unsafe { ReleaseCapture() };
    if let Some((to, cmd)) = asked {
        send(Some(to), cmd.encode());
    }
}
