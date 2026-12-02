//! The app-button scenario's own windows: a 1280×800 window to capture and a second one on top
//! of it. They live on their own thread, so they keep answering while the bench waits.

use std::sync::mpsc;
use std::thread::JoinHandle;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, UpdateWindow};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, PCWSTR};

/// Size of the window being captured (R11).
pub const SIZE: (i32, i32) = (1280, 800);
/// The captured window's fill, as red, green, blue; the cover is a different colour.
pub const COLOUR: [u8; 3] = [0x20, 0x80, 0x40];
const AT: (i32, i32) = (200, 150);
const MARGIN: i32 = 40;

/// The name SnaprKaps lists these windows under.
pub fn exe_name() -> Result<String, String> {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .ok_or_else(|| "cannot read the bench's own file name".into())
}

pub struct TestWindows {
    thread: u32,
    join: Option<JoinHandle<()>>,
}

extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: default handling.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

/// Creates and shows one borderless window filled with `colour`.
fn window(
    class: PCWSTR,
    colour: u32,
    ex: WINDOW_EX_STYLE,
    at: (i32, i32),
    size: (i32, i32),
) -> windows_core::Result<HWND> {
    // SAFETY: class registration and window creation with static strings on this thread.
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: class,
            hbrBackground: CreateSolidBrush(COLORREF(colour)),
            ..Default::default()
        };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(
            ex,
            class,
            w!("snaprkaps-bench target"),
            WS_POPUP | WS_VISIBLE,
            at.0,
            at.1,
            size.0,
            size.1,
            None,
            None,
            Some(instance),
            None,
        )?;
        let _ = UpdateWindow(hwnd);
        Ok(hwnd)
    }
}

fn both() -> windows_core::Result<[HWND; 2]> {
    let target = window(
        w!("SnaprKaps.bench.target"),
        u32::from_le_bytes([COLOUR[0], COLOUR[1], COLOUR[2], 0]),
        WINDOW_EX_STYLE(0),
        AT,
        SIZE,
    )?;
    // A tool window, so SnaprKaps does not list the cover as a second window of the app.
    let cover = window(
        w!("SnaprKaps.bench.cover"),
        0x0060_3090,
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        (AT.0 - MARGIN, AT.1 - MARGIN),
        (SIZE.0 + 2 * MARGIN, SIZE.1 + 2 * MARGIN),
    )?;
    Ok([target, cover])
}

impl TestWindows {
    pub fn open() -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();
        let join = std::thread::spawn(move || {
            let made = both();
            // SAFETY: plain query of this thread's id.
            let id = unsafe { GetCurrentThreadId() };
            let ok = made.as_ref().map(|_| id).map_err(|e| e.to_string());
            if tx.send(ok).is_err() {
                return;
            }
            let Ok(windows) = made else { return };
            let mut msg = MSG::default();
            // SAFETY: this thread's own message loop; the windows are destroyed on it.
            unsafe {
                while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
                    DispatchMessageW(&msg);
                }
                for w in windows {
                    let _ = DestroyWindow(w);
                }
            }
        });
        let thread = rx
            .recv()
            .map_err(|_| "the test window thread stopped")?
            .map_err(|e| format!("cannot create the test windows: {e}"))?;
        // Let the compositor draw them before the first capture.
        std::thread::sleep(std::time::Duration::from_millis(500));
        Ok(Self {
            thread,
            join: Some(join),
        })
    }
}

impl Drop for TestWindows {
    fn drop(&mut self) {
        // SAFETY: asks our own thread's message loop to end.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}
