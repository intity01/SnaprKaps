//! The snapr annotation editor: a normal, resizable window per capture, drawn with egui
//! (phantom-kit theme) on Direct3D 11.
//!
//! All editor windows live on one editor thread, started the first time an editor opens, so
//! the capture thread never waits for the editor and egui costs nothing until it is used.

mod bar;
mod canvas;
mod cursor;
mod gfx;
mod keys;
mod nav;
mod output;
mod paint;
mod place;
mod stroke;
mod tiles;
mod toolbar;
mod ui;
mod view;
mod win;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use snapr_annotate::{Fonts, Image, Rgba};
use snapr_settings::Saver;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, SetProcessWorkingSetSize, INFINITE,
};
use windows::Win32::UI::WindowsAndMessaging::*;

pub use output::default_name;

const WM_OPEN: u32 = WM_APP + 1;

/// Timings the editor reports (snapr writes them to its `--trace` file for snapr-bench).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Report {
    /// From the click passed to [`Editors::open`] to the window shown with its first frame.
    /// `cold` is the first window since the editor thread started.
    FirstFrame { ms: f64, cold: bool },
    /// One press-drag-release in a window: frames drawn, the slowest frame's work (input
    /// handling, layout, canvas, GPU commands; without waiting in `Present`), the longest wait
    /// in `Present` (the swap chain waiting for the display), and the longest gap between frames.
    Stroke {
        frames: u32,
        max_frame_ms: f64,
        max_present_ms: f64,
        max_gap_ms: f64,
    },
    /// The last editor window closed; the working set was trimmed.
    AllClosed,
}

/// Receives [`Report`]s on the editor thread.
pub type Reporter = Arc<dyn Fn(Report) + Send + Sync>;

/// Called on the editor thread with a sentence when an editor window cannot be shown
/// (Direct3D or the window could not be created), so snapr can tell the user.
pub type ProblemHook = Arc<dyn Fn(String) + Send + Sync>;

/// Called on the editor thread after Save wrote a file, with its path and the image saved;
/// the window then closes.
pub type SavedHook = Arc<dyn Fn(std::path::PathBuf, Image) + Send + Sync>;

pub(crate) fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// What every editor window starts with.
#[derive(Clone)]
pub struct Config {
    /// Toolbar colours; the first is selected when a window opens.
    pub palette: Vec<Rgba>,
    /// Starting stroke width.
    pub width: f32,
    /// When auto-save is on: also writes `..._edited.png` on every Ctrl+C / Ctrl+S.
    pub saver: Option<Saver>,
    /// Gets timings, when snapr runs with `--trace`.
    pub report: Option<Reporter>,
    /// Told about every file Save wrote (snapr shows a toast for it).
    pub saved: Option<SavedHook>,
    /// Told when an editor window cannot be shown.
    pub problem: Option<ProblemHook>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            palette: ui::PALETTE.to_vec(),
            width: 4.0,
            saver: None,
            report: None,
            saved: None,
            problem: None,
        }
    }
}

/// Handle to the editor thread. Cheap to clone; opening is asynchronous.
#[derive(Clone)]
pub struct Editors {
    thread: u32,
    tx: Sender<(Image, Instant)>,
    open: Arc<AtomicUsize>,
}

impl Editors {
    /// Starts the editor thread (its Direct3D device, window class and fonts are created
    /// there, off the caller's thread). Fails, without panicking, when the thread cannot start.
    pub fn start(config: Config) -> Result<Self, String> {
        let (tx, rx) = channel();
        let (id_tx, id_rx) = channel();
        let open = Arc::new(AtomicUsize::new(0));
        let count = open.clone();
        std::thread::Builder::new()
            .name("snapr-editor".into())
            .spawn(move || run(rx, id_tx, count, config))
            .map_err(|e| format!("The editor could not start: {e}"))?;
        let thread = id_rx
            .recv()
            .map_err(|_| "The editor stopped while starting.".to_string())?;
        Ok(Self { thread, tx, open })
    }

    /// Editor windows open right now (requested but not yet shown count too).
    pub fn open_windows(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }

    /// Opens an editor window for `image` (top-down BGRA). `clicked` is when the user asked
    /// for it; the first-frame time is reported from there. `false` when the editor thread
    /// has stopped (start a new one); the window count is then left as it was.
    pub fn open(&self, image: Image, clicked: Instant) -> bool {
        self.open.fetch_add(1, Ordering::SeqCst);
        if self.tx.send((image, clicked)).is_err() {
            self.open.fetch_sub(1, Ordering::SeqCst);
            return false;
        }
        // SAFETY: posting to the editor thread's queue, which exists once `start` returned.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_OPEN, WPARAM(0), LPARAM(0)) };
        true
    }
}

fn run(rx: Receiver<(Image, Instant)>, id_tx: Sender<u32>, open: Arc<AtomicUsize>, config: Config) {
    let mut msg = MSG::default();
    // SAFETY: creates this thread's message queue before its id is published.
    unsafe {
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let _ = id_tx.send(GetCurrentThreadId());
    }
    let problem = |msg: String| {
        if let Some(p) = &config.problem {
            p(msg);
        }
    };
    let gpu = match gfx::Gpu::new() {
        Ok(g) => g,
        Err(e) => {
            // The thread ends: its queue goes, so `open` reports false from now on and any
            // request already sent is dropped and uncounted.
            problem(format!(
                "The editor could not start Direct3D: {}",
                e.message()
            ));
            while rx.try_recv().is_ok() {
                open.fetch_sub(1, Ordering::SeqCst);
            }
            return;
        }
    };
    let fonts = Fonts::system().map(std::rc::Rc::new);
    let mut views: Vec<view::View> = Vec::new();
    let mut cold = true;
    loop {
        // SAFETY: standard message pump on this thread.
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                return;
            }
            if msg.message == WM_OPEN {
                while let Ok((img, clicked)) = rx.try_recv() {
                    let outer = place::placement(&img, config.palette.len());
                    let opened = (clicked, std::mem::replace(&mut cold, false));
                    match view::View::open(&gpu, img, fonts.clone(), &config, outer, opened) {
                        Ok(v) => views.push(v),
                        Err(e) => {
                            open.fetch_sub(1, Ordering::SeqCst);
                            problem(format!("The editor window could not open: {}", e.message()));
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
        let before = views.len();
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
        if views.is_empty() && before > 0 {
            all_closed(&gpu, &config);
        }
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

/// The last window closed: hand egui's and the canvases' pages back to Windows.
fn all_closed(gpu: &gfx::Gpu, config: &Config) {
    // SAFETY: the immediate context is used only on this thread. Direct3D 11 destroys
    // released resources lazily; ClearState drops the context's own references and Flush
    // lets the driver free the closed windows' textures and swap chains now.
    unsafe {
        gpu.context.ClearState();
        gpu.context.Flush();
    }
    // SAFETY: (usize::MAX, usize::MAX) asks Windows to trim this process's working set.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
    if let Some(r) = &config.report {
        r(Report::AllClosed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_after_the_editor_thread_ended_leaves_the_count_alone() {
        let (tx, rx) = channel();
        drop(rx);
        let editors = Editors {
            thread: 0,
            tx,
            open: Arc::new(AtomicUsize::new(0)),
        };
        assert!(!editors.open(Image::filled(1, 1, [0, 0, 0, 255]), Instant::now()));
        assert_eq!(editors.open_windows(), 0);
    }
}
