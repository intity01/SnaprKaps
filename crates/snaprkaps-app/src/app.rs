//! One capture from hotkey to clipboard, plus Mode Bar state coordination.

use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use snaprkaps_annotate::frame::Framer;
use snaprkaps_annotate::Image;
use snaprkaps_capture::{monitors, Gpu};
use snaprkaps_core::apps_list::AppGroup;
use snaprkaps_core::{CaptureMode, Point, Rect, Selection};
use snaprkaps_overlay::Overlay;
use snaprkaps_record::AudioConfig;
use snaprkaps_settings::{Saver, Settings};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::rec::{RecordController, SavedBar};
use crate::toast::Toast;
use crate::trace::{ms, Trace};

mod actions;
mod app_capture;
mod bar_flow;
mod bar_keys;
mod bar_pointer;
mod bar_view;
mod capture_keys;
mod deliver;
mod editors;
mod ocr_flow;
mod record;
mod record_devices;
mod record_end;
mod session;

use session::{trim_memory, Session};

/// How long to wait for the screen capture before giving up.
const CAPTURE_TIMEOUT: Duration = Duration::from_millis(1500);
/// Logical pixels the pointer must travel before a press becomes a drag.
const DRAG_THRESHOLD: f32 = 4.0;

pub struct App {
    pub(super) owner: HWND,
    pub(super) gpu: Option<Gpu>,
    pub(super) overlay: Overlay,
    pub(super) session: Option<Session>,
    pub(super) trace: Trace,
    pub(super) toast: Toast,
    /// The editor thread, started the first time a toast or settings window opens.
    pub(super) editors: Option<snaprkaps_editor::Editors>,
    /// What editors start with (palette, width, auto-save of edits).
    pub(super) editor_config: snaprkaps_editor::Config,
    /// The auto-save writer, when auto-save is on.
    pub(super) saver: Option<Saver>,
    pub(super) settings: Settings,
    pub(super) settings_path: Option<PathBuf>,
    pub(super) mode: CaptureMode,
    pub(super) last_region: Option<Rect>,
    pub(super) last_image: Option<Rc<Image>>,
    pub(super) framer: Framer,
    /// The keyboard hook, while SnaprKaps replaces the Windows capture keys.
    pub(super) takeover: Option<crate::win_keys::Takeover>,
    /// The apps listed last, which the next first frame draws.
    pub(super) known_apps: Vec<AppGroup>,
    pub(super) initial_bar: Option<app_capture::FirstBar>,
    pub(super) record: Option<RecordController>,
    pub(super) saved: Option<SavedBar>,
    pub(super) last_rec_audio: AudioConfig,
    pub(super) pending_record_mode: bool,
}

impl App {
    pub fn new(
        owner: HWND,
        trace: Trace,
        toast_clicked: u32,
        settings: Settings,
        settings_path: Option<PathBuf>,
        saver: Option<Saver>,
    ) -> windows_core::Result<Self> {
        let gpu = Gpu::new()?;
        let mut overlay = Overlay::new()?;
        // Warm up D2D/DirectWrite + static Mode Bar now so the first hotkey press is fast.
        let desktop = monitors::current().0;
        overlay.prepare(&gpu, &desktop)?;
        let known_apps = app_capture::listed_apps(&settings);
        let first_bar = app_capture::warm_first_bar(
            &mut overlay,
            &desktop,
            CaptureMode::Region,
            &known_apps,
            &settings,
        );
        let toast = Toast::new(owner, toast_clicked)?;
        trim_memory();
        let editor_config = crate::config::editor_config(
            &settings,
            saver.clone(),
            trace.editor_reporter(),
            Some(crate::config::saved_hook(owner)),
            Some(crate::config::problem_hook(owner)),
        );
        let start_audio = crate::config::start_audio(&settings.record);
        crate::rec::set_countdown_seconds(settings.record.countdown_s);
        let mut app = Self {
            owner,
            gpu: Some(gpu),
            overlay,
            session: None,
            trace,
            toast,
            editors: None,
            editor_config,
            saver,
            settings,
            settings_path,
            mode: CaptureMode::Region,
            last_region: None,
            last_image: None,
            framer: Framer::in_language(crate::host::thai_ui()),
            known_apps,
            takeover: None,
            initial_bar: Some(first_bar),
            record: None,
            saved: None,
            last_rec_audio: start_audio,
            pending_record_mode: false,
        };
        app.sync_takeover();
        Ok(app)
    }

    /// Hotkey pressed: show the overlay + Mode Bar at once and capture behind it.
    pub fn begin(&mut self) {
        if self.session.is_some() || self.record.is_some() {
            self.pending_record_mode = false;
            return;
        }
        self.saved.take_if(|bar| bar.clip.is_some()); // A failed save stays until closed.
        self.overlay.take_events();
        self.mode = CaptureMode::Region; // always open here, not in the mode used last
        if let Err(e) = self.try_begin(Instant::now()) {
            self.abort();
            crate::host::capture_failed(&e);
        }
    }

    fn try_begin(&mut self, t0: Instant) -> windows_core::Result<()> {
        let (desktop, handles) = monitors::current();
        let mut at = POINT::default();
        // SAFETY: plain cursor query before drawing Mode Bar on that monitor.
        let has_cursor = unsafe { GetCursorPos(&mut at) }.is_ok();
        let cursor_pt = has_cursor.then_some(Point::new(at.x, at.y));
        let bar_monitor = app_capture::bar_monitor(&desktop, cursor_pt);
        let initial_layout = app_capture::ensure_initial_bar(
            &mut self.initial_bar,
            bar_monitor,
            desktop.monitors().len(),
            self.mode,
            self.pending_record_mode,
            &self.known_apps,
            &self.settings,
        )
        .clone();

        let t_ready = Instant::now();
        let open_animate = self.settings.bar.animation && crate::host::system_animations();
        let (t_overlay, job, canvas) = app_capture::start_overlay_capture(
            self.owner,
            &mut self.overlay,
            &mut self.toast,
            &mut self.gpu,
            &desktop,
            &handles,
            &initial_layout,
            open_animate,
        )?;
        let threshold = desktop
            .monitors()
            .iter()
            .find(|m| m.primary)
            .map_or(4, |m| m.px(DRAG_THRESHOLD));

        let bar_hover = has_cursor.then_some(Point::new(at.x, at.y));
        let session = bar_flow::finish_bar_setup(
            self,
            Selection::new(desktop.clone(), threshold),
            desktop,
            job,
            canvas,
            t_overlay,
            t_ready,
            t0,
            bar_monitor,
            bar_hover,
        );
        self.session = Some(session);
        app_capture::activate_demo_overlay(self);
        Ok(())
    }

    pub fn pump(&mut self) {
        bar_flow::pump(self);
    }

    pub(super) fn finish(&mut self, region: Option<Rect>) {
        if region.is_none() {
            app_capture::cancel_with_fade(self);
            return;
        }
        let t_up = Instant::now();
        crate::host::stop_watchdog(self.owner);
        let stats = self.overlay.stats();
        self.overlay.hide();
        let Some(mut s) = self.session.take() else {
            return;
        };
        let picked_hwnd = match s.selection.last_pick() {
            Some(snaprkaps_core::PickKind::Window(idx)) => {
                s.visible_windows.get(idx).map(|w| w.hwnd)
            }
            _ => None,
        };
        if s.record_mode {
            drop(s.job.take());
            drop(s.canvas.take());
            self.overlay.reset();
            if let Some(r) = region {
                if let Some(hwnd) = picked_hwnd {
                    self.open_record_window(hwnd);
                } else {
                    self.open_record_region(r, &s.desktop);
                }
            }
            drop(s);
            trim_memory();
            return;
        }
        if s.ocr_mode {
            self.finish_ocr(
                region,
                picked_hwnd,
                (s.canvas.take(), s.job.take()),
                &s.desktop,
            );
            self.overlay.reset();
            drop(s);
            trim_memory();
            return;
        }
        let mut copied = None;
        let mut repeat_region = region;
        if let (Some(r), Some(gpu)) = (region, self.gpu.clone()) {
            let res = self.copy_still_selection(
                &gpu,
                picked_hwnd,
                (s.canvas.take(), s.job.take()),
                &s.desktop,
                r,
            );
            match res {
                Ok(Some(picked)) => {
                    copied = Some(picked.copied);
                    repeat_region = picked.repeat_region;
                    s.timings.copied = true;
                    s.timings.width = picked.width;
                    s.timings.height = picked.height;
                }
                Ok(None) => {}
                Err(e) => {
                    let what = crate::host::pick("คัดลอกภาพไม่ได้", "Could not copy the capture");
                    crate::host::warn(&format!("{what}: {e}"))
                }
            }
        }
        s.timings.up_to_clipboard_ms = ms(t_up.elapsed());
        if let Some(copied) = copied {
            self.after_copy(copied, repeat_region);
            s.timings.up_to_toast_ms = ms(t_up.elapsed());
        }
        s.timings.autosave = self.saver.is_some();
        self.overlay.reset();
        s.timings.take_frames(&stats);
        self.trace.record(&s.timings);
        drop(s);
        trim_memory();
    }

    pub(super) fn abort(&mut self) {
        crate::host::stop_watchdog(self.owner);
        self.overlay.hide();
        self.overlay.reset();
        self.session = None;
        self.pending_record_mode = false;
        self.gpu = None;
        trim_memory();
    }
}
