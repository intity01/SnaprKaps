//! Watching from the outside: clipboard changes, overlay windows, monitor facts.

use std::cell::Cell;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HGLOBAL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, EnumDisplaySettingsW, BITMAPINFOHEADER, DEVMODEW, ENUM_CURRENT_SETTINGS,
};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, CloseClipboard, GetClipboardData, OpenClipboard,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, Result, PCWSTR};

pub const OVERLAY: PCWSTR = w!("snapr.overlay");
pub const TOAST: PCWSTR = w!("snapr.toast");
pub const EDITOR: PCWSTR = w!("snapr-editor");

thread_local! {
    static CLIP_CHANGED: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub fn dpi_aware() {
    // SAFETY: constant argument.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// A message-only window that records when the clipboard changes.
pub struct ClipboardWatch;

impl ClipboardWatch {
    pub fn new() -> Result<Self> {
        // SAFETY: class registration and a message-only window with static strings.
        unsafe {
            let instance = GetModuleHandleW(None)?.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(clip_proc),
                hInstance: instance,
                lpszClassName: w!("snapr.bench.clip"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("snapr.bench.clip"),
                w!(""),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance),
                None,
            )?;
            AddClipboardFormatListener(hwnd)?;
        }
        Ok(Self)
    }

    /// Forgets earlier changes.
    pub fn arm(&self) {
        pump();
        CLIP_CHANGED.with(|c| c.set(None));
    }

    /// When the clipboard changed after `arm`, waiting up to `timeout`.
    pub fn wait(&self, timeout: Duration) -> Option<Instant> {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            pump();
            if let Some(t) = CLIP_CHANGED.with(Cell::get) {
                return Some(t);
            }
            std::thread::yield_now();
        }
        None
    }
}

fn pump() {
    let mut msg = MSG::default();
    // SAFETY: drains this thread's queue.
    unsafe {
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&msg);
        }
    }
}

extern "system" fn clip_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CLIPBOARDUPDATE {
        let now = Instant::now();
        CLIP_CHANGED.with(|c| {
            if c.get().is_none() {
                c.set(Some(now));
            }
        });
        return LRESULT(0);
    }
    // SAFETY: default handling.
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}

/// Polls `ready` every iteration until it is true or `timeout` passes; returns when it was.
pub fn wait_until(timeout: Duration, mut ready: impl FnMut() -> bool) -> Option<Instant> {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if ready() {
            return Some(Instant::now());
        }
        std::thread::yield_now();
    }
    None
}

pub fn snapr_overlay_visible() -> bool {
    visible(OVERLAY)
}

/// The first visible window of `class`.
fn find_visible(class: PCWSTR) -> Option<HWND> {
    // SAFETY: read-only window queries.
    unsafe {
        FindWindowW(class, None)
            .ok()
            .filter(|h| IsWindowVisible(*h).as_bool())
    }
}

pub fn visible(class: PCWSTR) -> bool {
    find_visible(class).is_some()
}

/// Screen rectangle of the visible window of `class`.
pub fn window_rect(class: PCWSTR) -> Option<RECT> {
    let h = find_visible(class)?;
    let mut r = RECT::default();
    // SAFETY: read-only query with a valid out pointer.
    unsafe { GetWindowRect(h, &mut r) }.ok()?;
    Some(r)
}

/// Client area of the visible window of `class`, in screen coordinates.
pub fn client_rect(class: PCWSTR) -> Option<RECT> {
    let h = find_visible(class)?;
    let mut r = RECT::default();
    let mut origin = POINT::default();
    // SAFETY: read-only queries with valid out pointers.
    unsafe {
        GetClientRect(h, &mut r).ok()?;
        ClientToScreen(h, &mut origin).ok().ok()?;
    }
    Some(RECT {
        left: origin.x,
        top: origin.y,
        right: origin.x + r.right,
        bottom: origin.y + r.bottom,
    })
}

/// The foreground window is a window of `class`.
pub fn foreground_is(class: PCWSTR) -> bool {
    find_visible(class).is_some_and(|h| foreground() == h)
}

/// Asks the window of `class` to close, as its close button would.
pub fn close(class: PCWSTR) {
    // SAFETY: posting WM_CLOSE to one of snapr's own windows.
    unsafe {
        if let Ok(h) = FindWindowW(class, None) {
            let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
}

/// Closes whatever a failed round left open in snapr (the overlay or the tray menu), with
/// messages to snapr's own windows. A real Esc key would go to whichever window is in front,
/// which can be the user's own program.
pub fn dismiss_snapr() {
    const VK_ESCAPE: usize = 0x1B;
    if let Some(overlay) = find_visible(OVERLAY) {
        // SAFETY: posting a key message to snapr's own overlay window.
        let _ = unsafe { PostMessageW(Some(overlay), WM_KEYDOWN, WPARAM(VK_ESCAPE), LPARAM(0)) };
    }
    // SAFETY: asks snapr's own main window to end its menu.
    unsafe {
        if let Ok(h) = FindWindowW(w!("snapr.main"), None) {
            let _ = PostMessageW(Some(h), WM_CANCELMODE, WPARAM(0), LPARAM(0));
        }
    }
}

/// Asks snapr (process `pid`) to open its tray menu, as a right click on the icon would.
pub fn open_tray_menu(pid: u32) -> Option<()> {
    // snapr's tray callback message (`WM_APP + 1`).
    const WM_TRAY: u32 = WM_APP + 1;
    // SAFETY: posting to snapr's own main window.
    unsafe {
        let h = FindWindowW(w!("snapr.main"), None).ok()?;
        // A click on the icon would let snapr come to the front; pass that right on.
        let _ = AllowSetForegroundWindow(pid);
        let click = LPARAM(WM_RBUTTONUP as isize);
        PostMessageW(Some(h), WM_TRAY, WPARAM(0), click).ok()
    }
}

/// Screen rectangle of the popup menu that process `pid` has open. Every menu window is
/// looked at: Windows keeps hidden ones around, so the first one found may not be ours.
pub fn menu_of(pid: u32) -> Option<RECT> {
    let mut last = None;
    // SAFETY: read-only window queries with valid out pointers.
    unsafe {
        while let Ok(h) = FindWindowExW(None, last, w!("#32768"), None) {
            let mut owner = 0u32;
            GetWindowThreadProcessId(h, Some(&mut owner));
            if owner == pid && IsWindowVisible(h).as_bool() {
                let mut r = RECT::default();
                return GetWindowRect(h, &mut r).ok().map(|_| r);
            }
            last = Some(h);
        }
    }
    None
}

/// Width and height of the picture on the clipboard.
pub fn clipboard_image_size() -> Option<(i32, i32)> {
    const CF_DIB: u32 = 8;
    // Another program may hold the clipboard for a moment after it changes.
    // SAFETY: opens, reads and closes the clipboard on this thread; the locked memory is a
    // DIB, which starts with a BITMAPINFOHEADER, and is only read while locked.
    unsafe {
        wait_until(Duration::from_millis(500), || OpenClipboard(None).is_ok())?;
        let size = GetClipboardData(CF_DIB).ok().and_then(|h| {
            let memory = HGLOBAL(h.0);
            let header = GlobalLock(memory) as *const BITMAPINFOHEADER;
            let size = (!header.is_null() && GlobalSize(memory) >= size_of::<BITMAPINFOHEADER>())
                .then(|| ((*header).biWidth, (*header).biHeight.abs()));
            let _ = GlobalUnlock(memory);
            size
        });
        let _ = CloseClipboard();
        size
    }
}

/// True when the foreground window differs from `before` and covers the primary monitor,
/// which is what the Snipping Tool overlay looks like from outside.
pub fn fullscreen_foreground_other_than(before: HWND) -> bool {
    // SAFETY: read-only window queries.
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() || fg == before {
            return false;
        }
        let mut r = RECT::default();
        let _ = GetWindowRect(fg, &mut r);
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        r.left <= 0 && r.top <= 0 && r.right >= w && r.bottom >= h
    }
}

pub fn foreground() -> HWND {
    // SAFETY: read-only query.
    unsafe { GetForegroundWindow() }
}

/// Primary monitor size in physical pixels.
pub fn primary_size() -> (i32, i32) {
    // SAFETY: metric queries.
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

/// One refresh interval of the primary display, in milliseconds.
pub fn refresh_ms() -> f64 {
    let mut dm = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    // SAFETY: `dm` is a sized DEVMODEW.
    let ok = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut dm) }.as_bool();
    let hz = if ok && dm.dmDisplayFrequency > 1 {
        dm.dmDisplayFrequency
    } else {
        60
    };
    1000.0 / hz as f64
}
