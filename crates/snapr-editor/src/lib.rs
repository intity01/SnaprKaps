//! The snapr annotation editor: a normal, resizable window per capture, drawn with egui
//! (phantom-kit theme) on Direct3D 11.
//!
//! All editor windows live on one editor thread, started the first time an editor opens, so
//! the capture thread never waits for the editor and egui costs nothing until it is used.

mod canvas;
mod gfx;
mod keys;
mod output;
mod paint;
mod ui;
mod view;
mod win;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use snapr_annotate::{Fonts, Image, Rgba};
use snapr_settings::Saver;
use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{GetCurrentThreadId, INFINITE};
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::*;

pub use output::default_name;

const WM_OPEN: u32 = WM_APP + 1;

/// What every editor window starts with.
#[derive(Clone)]
pub struct Config {
    /// Toolbar colours; the first is selected when a window opens.
    pub palette: Vec<Rgba>,
    /// Starting stroke width.
    pub width: f32,
    /// When auto-save is on: also writes `..._edited.png` on every Ctrl+C / Ctrl+S.
    pub saver: Option<Saver>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            palette: ui::PALETTE.to_vec(),
            width: 4.0,
            saver: None,
        }
    }
}

/// Handle to the editor thread. Cheap to clone; opening is asynchronous.
#[derive(Clone)]
pub struct Editors {
    thread: u32,
    tx: Sender<Image>,
    open: Arc<AtomicUsize>,
}

impl Editors {
    /// Starts the editor thread (its Direct3D device, window class and fonts are created
    /// there, off the caller's thread).
    pub fn start(config: Config) -> Self {
        let (tx, rx) = channel();
        let (id_tx, id_rx) = channel();
        let open = Arc::new(AtomicUsize::new(0));
        let count = open.clone();
        std::thread::Builder::new()
            .name("snapr-editor".into())
            .spawn(move || run(rx, id_tx, count, config))
            .expect("spawning the editor thread");
        let thread = id_rx.recv().expect("the editor thread reports its id");
        Self { thread, tx, open }
    }

    /// Editor windows open right now (requested but not yet shown count too).
    pub fn open_windows(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }

    /// Opens an editor window for `image` (top-down BGRA).
    pub fn open(&self, image: Image) {
        self.open.fetch_add(1, Ordering::SeqCst);
        if self.tx.send(image).is_ok() {
            // SAFETY: posting to the editor thread's queue, which exists once `start` returned.
            let _ = unsafe { PostThreadMessageW(self.thread, WM_OPEN, WPARAM(0), LPARAM(0)) };
        }
    }
}

/// The window's outer rectangle: the image at one image pixel per screen pixel plus the
/// toolbar, inside the work area of the monitor under the cursor, centred.
fn placement(img: &Image) -> RECT {
    let mut pt = POINT::default();
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: plain queries with valid out pointers.
    let dpi = unsafe {
        let _ = GetCursorPos(&mut pt);
        let _ = GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi);
        GetDpiForSystem()
    };
    let work = mi.rcWork;
    let ppp = dpi as f32 / 96.0;
    let frame_w = 16;
    let frame_h = 39 + (ui::TOOLBAR * ppp) as i32;
    let max_w = work.right - work.left;
    let max_h = work.bottom - work.top;
    let min_w = (ui::MIN_WIDTH * ppp) as i32 + frame_w;
    let w = (img.width as i32 + frame_w).clamp(min_w.min(max_w), max_w);
    let h = (img.height as i32 + frame_h).clamp(360.min(max_h), max_h);
    let left = work.left + (max_w - w) / 2;
    let top = work.top + (max_h - h) / 2;
    RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    }
}

fn run(rx: Receiver<Image>, id_tx: Sender<u32>, open: Arc<AtomicUsize>, config: Config) {
    let mut msg = MSG::default();
    // SAFETY: creates this thread's message queue before its id is published.
    unsafe {
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let _ = id_tx.send(GetCurrentThreadId());
    }
    let gpu = match gfx::Gpu::new() {
        Ok(g) => g,
        Err(_) => return,
    };
    let fonts = Fonts::system().map(std::rc::Rc::new);
    let mut views: Vec<view::View> = Vec::new();
    loop {
        // SAFETY: standard message pump on this thread.
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                return;
            }
            if msg.message == WM_OPEN {
                while let Ok(img) = rx.try_recv() {
                    let outer = placement(&img);
                    match view::View::open(&gpu, img, fonts.clone(), &config, outer) {
                        Ok(v) => views.push(v),
                        Err(_) => {
                            open.fetch_sub(1, Ordering::SeqCst);
                        }
                    }
                }
                continue;
            }
            // SAFETY: dispatching a message retrieved above.
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        let now = Instant::now();
        let mut wake: Option<Instant> = None;
        views.retain_mut(|v| match v.next_paint() {
            Some(t) if t <= now => {
                let keep = matches!(v.paint(&gpu), view::Status::Open);
                if !keep {
                    open.fetch_sub(1, Ordering::SeqCst);
                }
                keep
            }
            other => {
                wake = match (wake, other) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
                true
            }
        });
        let timeout = wake.map_or(INFINITE, |t| {
            t.saturating_duration_since(Instant::now())
                .min(Duration::from_secs(60))
                .as_millis() as u32
        });
        if views
            .iter()
            .all(|v| v.next_paint().is_none_or(|t| t > Instant::now()))
        {
            // SAFETY: waits for input or the next scheduled repaint.
            unsafe { MsgWaitForMultipleObjects(None, false, timeout, QS_ALLINPUT) };
        }
    }
}
