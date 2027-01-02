//! The SnaprKaps annotation editor: a normal, resizable window per capture, drawn with egui
//! (phantom-kit theme) on Direct3D 11.
//!
//! All editor windows live on one editor thread, started the first time an editor opens, so
//! the capture thread never waits for the editor and egui costs nothing until it is used.

mod about_meta;
mod canvas;
mod cursor;
mod deck;
mod deck_bake;
mod deck_bar;
mod deck_bars;
mod deck_crop;
mod deck_plate;
mod deck_strip;
mod dialogs;
mod fields;
mod frame_options;
mod frame_panel;
mod frame_preview;
mod frame_swatches;
mod gfx;
mod icons;
mod keys;
pub mod library_bridge;
mod library_cards;
mod library_data;
mod library_thumbs;
mod library_ui;
mod library_win;
mod nav;
mod ocr;
mod ocr_scale;
mod output;
mod output_preview;
mod paint;
mod place;
mod prefs_about;
mod prefs_bar;
pub mod prefs_bridge;
mod prefs_conflict;
mod prefs_frame;
mod prefs_key_state;
mod prefs_keycaps;
mod prefs_keys;
mod prefs_motion;
mod prefs_pickers;
mod prefs_pins;
mod prefs_shortcuts;
mod prefs_slot_rows;
mod prefs_slots;
mod prefs_tabs;
mod prefs_ui;
mod prefs_widgets;
mod prefs_win;
mod prefs_windows_keys;
mod record_hook;
mod runner;
mod setup_ui;
mod shortcuts;
#[cfg(test)]
mod show_tests;
mod stroke;
mod tiles;
mod tokens;
mod ui;
mod view;
mod wallpaper;
mod win;
mod win_inbox;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use runner::Cmd;
use snaprkaps_annotate::{Cut, Image, Rgba};
use snaprkaps_settings::{EditorShortcuts, FrameSettings, Saver};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};

pub use library_bridge::LibraryHost;
pub use ocr::recognize_bgra;
pub use output::default_name;
pub use prefs_bridge::{AppCandidate, AppPicture, PrefsHost, PrefsPage, SaveOutcome};
pub use prefs_motion::system_transparency;
pub use wallpaper::desktop_wallpaper_path;

pub(crate) const WM_OPEN: u32 = WM_APP + 1;

/// Timings the editor reports (SnaprKaps writes them to its `--trace` file for snaprkaps-bench).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Report {
    /// From the click passed to [`Editors::open`] to the window shown with its first frame.
    /// `cold` is the first window since the editor thread started.
    FirstFrame { ms: f64, cold: bool },
    /// From request to first frame of Setup / Settings window.
    SettingsFirstFrame { ms: f64, cold: bool },
    /// One press-drag-release in a window: frames drawn, the slowest frame's work (input
    /// handling, layout, canvas, GPU commands; without waiting in `Present`), the longest wait
    /// in `Present` (the swap chain waiting for the display), and the longest gap between frames.
    Stroke {
        frames: u32,
        max_frame_ms: f64,
        max_present_ms: f64,
        max_gap_ms: f64,
    },
    /// The last window closed; the working set was trimmed.
    AllClosed,
}

/// Receives [`Report`]s on the editor thread.
pub type Reporter = Arc<dyn Fn(Report) + Send + Sync>;

/// Called on the editor thread with a sentence when an editor window cannot be shown
/// (Direct3D or the window could not be created), so SnaprKaps can tell the user.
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
    /// The default frame a new window starts with.
    pub frame: FrameSettings,
    /// The editor shortcuts; open windows take changes at once.
    pub keys: EditorShortcuts,
    /// When auto-save is on: also writes `..._edited.png` on every Ctrl+C / Ctrl+S.
    pub saver: Option<Saver>,
    /// Gets timings, when SnaprKaps runs with `--trace`.
    pub report: Option<Reporter>,
    /// Told about every file Save wrote (SnaprKaps shows a toast for it).
    pub saved: Option<SavedHook>,
    /// Told when an editor window cannot be shown.
    pub problem: Option<ProblemHook>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            palette: ui::PALETTE.to_vec(),
            width: 4.0,
            frame: FrameSettings::default(),
            keys: EditorShortcuts::default(),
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
    tx: Sender<Cmd>,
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
            .name("snaprkaps-editor".into())
            .spawn(move || runner::run(rx, id_tx, count, config))
            .map_err(|e| {
                let what = place::pick("เปิด editor ไม่ได้", "The editor could not start");
                format!("{what}: {e}")
            })?;
        let thread = id_rx.recv().map_err(|_| {
            place::pick(
                "editor หยุดทำงานระหว่างเปิด",
                "The editor stopped while starting.",
            )
            .to_string()
        })?;
        Ok(Self { thread, tx, open })
    }

    /// Editor windows open right now (requested but not yet shown count too).
    pub fn open_windows(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }

    /// Opens an editor window for `image` (top-down BGRA), cut to `cut`. `clicked` is when the user asked
    /// for it; the first-frame time is reported from there. `false` when the editor thread
    /// has stopped (start a new one); the window count is then left as it was.
    pub fn open(&self, image: Image, cut: Cut, clicked: Instant) -> bool {
        self.open.fetch_add(1, Ordering::SeqCst);
        if self
            .tx
            .send(Cmd::OpenEditor((image, cut), clicked))
            .is_err()
        {
            self.open.fetch_sub(1, Ordering::SeqCst);
            return false;
        }
        // SAFETY: posting to the editor thread's queue, which exists once `start` returned.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_OPEN, WPARAM(0), LPARAM(0)) };
        true
    }

    /// Opens (or focuses) the Setup Wizard or Settings window.
    pub fn open_settings(&self, page: PrefsPage, host: PrefsHost, opened: Instant) -> bool {
        if self
            .tx
            .send(Cmd::OpenPrefs {
                page,
                host: Box::new(host),
                opened,
            })
            .is_err()
        {
            return false;
        }
        // SAFETY: posting to the editor thread's queue.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_OPEN, WPARAM(0), LPARAM(0)) };
        true
    }

    /// Opens (or focuses) the Offline Library Hub window.
    pub fn open_library(&self, host: LibraryHost) -> bool {
        if self.tx.send(Cmd::OpenLibrary(Box::new(host))).is_err() {
            return false;
        }
        // SAFETY: posting to the editor thread's queue.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_OPEN, WPARAM(0), LPARAM(0)) };
        true
    }

    /// Updates default palette/width/saver for subsequent editor windows.
    pub fn update_config(&self, config: Config) {
        if self.tx.send(Cmd::UpdateConfig(Box::new(config))).is_ok() {
            // SAFETY: posting to the editor thread's queue.
            let _ = unsafe { PostThreadMessageW(self.thread, WM_OPEN, WPARAM(0), LPARAM(0)) };
        }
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
        assert!(!editors.open(
            Image::filled(1, 1, [0, 0, 0, 255]),
            Cut::Rect,
            Instant::now()
        ));
        assert_eq!(editors.open_windows(), 0);
    }
}
