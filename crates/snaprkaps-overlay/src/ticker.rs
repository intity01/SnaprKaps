//! Frame ticks paced by the screen's refresh instead of a `SetTimer` timer.
//!
//! `SetTimer` fires on the system timer (about 15.6 ms steps), which drifts against a 60 Hz
//! refresh and caps 120/144 Hz screens near 64 frames per second, so short fades step unevenly.
//! While a fade runs, one helper thread waits for each vertical blank of the primary output and
//! posts [`WM_TICK`] to the overlay window. At most one tick is queued at a time, so a busy UI
//! thread skips frames instead of piling them up.

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::OnceLock;
use std::thread::Thread;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// Posted to the overlay window once per refresh while ticking.
pub const WM_TICK: u32 = WM_APP + 0x31;

/// Fallback pace when no output can be waited on (about 60 Hz).
const FALLBACK: Duration = Duration::from_millis(16);
/// A wait shorter than this did not block, so pace by sleeping instead of spinning.
const MIN_WAIT: Duration = Duration::from_millis(2);

static RUNNING: AtomicBool = AtomicBool::new(false);
static PENDING: AtomicBool = AtomicBool::new(false);
static TARGET: AtomicIsize = AtomicIsize::new(0);
static THREAD: OnceLock<Option<Thread>> = OnceLock::new();

/// Starts or stops ticks for `hwnd`.
pub fn set(hwnd: HWND, on: bool) {
    TARGET.store(hwnd.0 as isize, Ordering::Release);
    let was = RUNNING.swap(on, Ordering::AcqRel);
    if on && !was {
        if let Some(t) = THREAD.get_or_init(spawn) {
            t.unpark();
        }
    }
}

/// Called by the window procedure when a tick arrives, so the next one may be posted.
pub fn delivered() {
    PENDING.store(false, Ordering::Release);
}

fn spawn() -> Option<Thread> {
    std::thread::Builder::new()
        .name("snaprkaps-vblank".into())
        .spawn(run)
        .ok()
        .map(|h| h.thread().clone())
}

/// The output that shows the desktop origin, i.e. the primary screen.
fn primary_output() -> Option<IDXGIOutput> {
    // SAFETY: plain DXGI enumeration on this thread; every interface is owned locally.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut first = None;
        for a in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(a) else {
                break;
            };
            for o in 0.. {
                let Ok(output) = adapter.EnumOutputs(o) else {
                    break;
                };
                let Ok(desc) = output.GetDesc() else { continue };
                let r = desc.DesktopCoordinates;
                if r.left <= 0 && r.top <= 0 && r.right > 0 && r.bottom > 0 {
                    return Some(output);
                }
                first.get_or_insert(output);
            }
        }
        first
    }
}

fn run() {
    let mut output = primary_output();
    loop {
        if !RUNNING.load(Ordering::Acquire) {
            std::thread::park();
            // Screens may have changed while idle.
            output = primary_output();
            continue;
        }
        let start = Instant::now();
        // SAFETY: `WaitForVBlank` blocks this helper thread only; the output is owned here.
        let waited = output
            .as_ref()
            .is_some_and(|o| unsafe { o.WaitForVBlank() }.is_ok());
        if !waited || start.elapsed() < MIN_WAIT {
            std::thread::sleep(FALLBACK.saturating_sub(start.elapsed()));
        }
        if RUNNING.load(Ordering::Acquire) && !PENDING.swap(true, Ordering::AcqRel) {
            let hwnd = HWND(TARGET.load(Ordering::Acquire) as *mut core::ffi::c_void);
            // SAFETY: PostMessageW is thread-safe; a stale or null handle only makes it fail.
            if unsafe { PostMessageW(Some(hwnd), WM_TICK, WPARAM(0), LPARAM(0)) }.is_err() {
                PENDING.store(false, Ordering::Release);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_message_is_private_to_the_app_range() {
        assert!((WM_APP..0xC000).contains(&WM_TICK));
    }
}
