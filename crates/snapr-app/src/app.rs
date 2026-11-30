//! One capture from hotkey to clipboard, plus Mode Bar state coordination.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use snapr_annotate::Image;
use snapr_capture::{monitors, Canvas, CaptureJob, Gpu};
use snapr_core::apps_list::AppGroup;
use snapr_core::bar::{BarLayout, PopupKind};
use snapr_core::{CaptureMode, Desktop, Monitor, Point, Rect, Selection};
use snapr_overlay::Overlay;
use snapr_settings::{Saver, Settings};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::pixels::to_image;
use crate::toast::Toast;
use crate::trace::{ms, Timings, Trace};

mod actions;
mod app_capture;
mod bar_flow;
mod editors;

/// How long to wait for the screen capture before giving up.
const CAPTURE_TIMEOUT: Duration = Duration::from_millis(1500);
/// Logical pixels the pointer must travel before a press becomes a drag.
const DRAG_THRESHOLD: f32 = 4.0;

pub(super) struct Session {
    pub selection: Selection,
    pub desktop: Desktop,
    pub job: Option<CaptureJob>,
    pub canvas: Option<Canvas>,
    pub t_overlay: Instant,
    pub timings: Timings,
    pub bar_monitor: Monitor,
    pub groups: Vec<AppGroup>,
    pub bar_layout: BarLayout,
    pub bar_hover: Option<Point>,
    pub bar_popup: Option<(PopupKind, Rect)>,
    pub bar_click: bool,
}

pub struct App {
    pub(super) owner: HWND,
    pub(super) gpu: Option<Gpu>,
    pub(super) overlay: Overlay,
    pub(super) session: Option<Session>,
    pub(super) trace: Trace,
    pub(super) toast: Toast,
    /// The editor thread, started the first time a toast or settings window opens.
    pub(super) editors: Option<snapr_editor::Editors>,
    /// What editors start with (palette, width, auto-save of edits).
    pub(super) editor_config: snapr_editor::Config,
    /// The auto-save writer, when auto-save is on.
    pub(super) saver: Option<Saver>,
    pub(super) settings: Settings,
    pub(super) settings_path: Option<PathBuf>,
    pub(super) mode: CaptureMode,
    pub(super) last_region: Option<Rect>,
    pub(super) last_image: Option<Image>,
    pub(super) initial_bar: Option<(Monitor, usize, CaptureMode, BarLayout)>,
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
        let mon = app_capture::bar_monitor(&desktop, None);
        let init_layout = bar_flow::build_layout(
            mon,
            desktop.monitors().len(),
            CaptureMode::Region,
            &[],
            None,
        );
        let _ = overlay.warm_bar(&init_layout, mon.dpi);
        let toast = Toast::new(owner, toast_clicked)?;
        trim_memory();
        let editor_config = crate::config::editor_config(
            &settings,
            saver.clone(),
            trace.editor_reporter(),
            Some(crate::config::saved_hook(owner)),
            Some(crate::config::problem_hook(owner)),
        );
        Ok(Self {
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
            initial_bar: Some((
                mon,
                desktop.monitors().len(),
                CaptureMode::Region,
                init_layout,
            )),
        })
    }

    /// Hotkey pressed: show the overlay + Mode Bar at once and capture behind it.
    pub fn begin(&mut self) {
        if self.session.is_some() {
            return;
        }
        self.overlay.take_events();
        if let Err(e) = self.try_begin(Instant::now()) {
            self.abort();
            crate::host::warn(&format!("Capture failed: {e}"));
        }
    }

    fn try_begin(&mut self, t0: Instant) -> windows_core::Result<()> {
        let (desktop, handles) = monitors::current();
        let gpu = match self.gpu.take() {
            Some(g) if !g.is_lost() => g,
            _ => Gpu::new()?,
        };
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
        );

        let t_ready = Instant::now();
        let shown = self
            .overlay
            .show(&gpu, &desktop, Some((initial_layout, bar_monitor.dpi)));
        self.gpu = Some(gpu.clone());
        shown?;
        let t_overlay = Instant::now();
        self.toast.hide();
        let wake = crate::host::frame_waker(self.owner);
        let job = CaptureJob::start(&gpu, &desktop, &handles, wake)?;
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
            t_overlay,
            t_ready,
            t0,
            bar_monitor,
            bar_hover,
        );
        self.session = Some(session);
        crate::host::start_watchdog(self.owner, CAPTURE_TIMEOUT);
        Ok(())
    }

    pub fn on_app_icons(&mut self) {
        app_capture::on_app_icons(self);
    }

    pub fn on_watchdog(&mut self) {
        crate::host::stop_watchdog(self.owner);
        if self.session.as_ref().is_some_and(|s| s.job.is_some()) {
            self.abort();
            crate::host::warn("Screen capture did not respond. Please try again.");
        }
    }

    pub fn on_frames(&mut self) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let Some(job) = s.job.as_mut() else { return };
        match job.poll() {
            Ok(Some(canvas)) => {
                crate::host::stop_watchdog(self.owner);
                s.job = None;
                s.timings.overlay_to_frozen_ms = ms(s.t_overlay.elapsed());
                let rect = s.selection.highlight();
                let bar_arg = (!s.selection.is_dragging()).then_some((
                    &s.bar_layout,
                    s.bar_monitor.dpi,
                    s.bar_hover,
                ));
                let shown = self
                    .overlay
                    .set_canvas(&canvas)
                    .and_then(|_| self.overlay.draw(rect, bar_arg));
                s.canvas = Some(canvas);
                self.overlay.activate();
                if let Err(e) = shown {
                    self.abort();
                    crate::host::warn(&format!("Capture failed: {e}"));
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.abort();
                crate::host::warn(&format!("Capture failed: {e}"));
            }
        }
    }

    pub fn pump(&mut self) {
        bar_flow::pump(self);
    }

    pub(super) fn finish(&mut self, region: Option<Rect>) {
        let t_up = Instant::now();
        crate::host::stop_watchdog(self.owner);
        let stats = self.overlay.stats();
        self.overlay.hide();
        let Some(mut s) = self.session.take() else {
            return;
        };
        let mut copied = None;
        if let (Some(r), Some(gpu)) = (region, self.gpu.clone()) {
            let canvas = match (s.canvas.take(), s.job.take()) {
                (Some(c), _) => Ok(c),
                (None, Some(job)) => job.finish(CAPTURE_TIMEOUT),
                (None, None) => Err(windows_core::Error::empty()),
            };
            match canvas.and_then(|c| self.copy(&gpu, &c, &s.desktop, r)) {
                Ok(mapped) => {
                    copied = mapped;
                    s.timings.copied = true;
                    s.timings.width = r.width();
                    s.timings.height = r.height();
                }
                Err(e) => crate::host::warn(&format!("Could not copy the capture: {e}")),
            }
        }
        s.timings.up_to_clipboard_ms = ms(t_up.elapsed());
        if let Some(img) = copied.as_ref().and_then(to_image) {
            if let Some(saver) = &self.saver {
                saver.save(img.clone(), snapr_editor::default_name(""));
            }
            self.last_region = region;
            self.last_image = Some(img.clone());
            let mut at = POINT::default();
            // SAFETY: plain query with a valid out pointer.
            let _ = unsafe { GetCursorPos(&mut at) };
            self.toast.show(img, at);
            s.timings.up_to_toast_ms = ms(t_up.elapsed());
        }
        s.timings.autosave = self.saver.is_some();
        drop(copied);
        self.overlay.reset();
        s.timings.frames = stats.frames;
        s.timings.max_frame_ms = stats.max_frame_ms;
        self.trace.record(&s.timings);
        drop(s);
        trim_memory();
    }

    fn abort(&mut self) {
        crate::host::stop_watchdog(self.owner);
        self.overlay.hide();
        self.overlay.reset();
        self.session = None;
        self.gpu = None;
        trim_memory();
    }
}

/// Hands unused pages back to Windows after a capture, so the idle footprint stays small.
pub(super) fn trim_memory() {
    // SAFETY: (usize::MAX, usize::MAX) asks Windows to trim this process's working set.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}
