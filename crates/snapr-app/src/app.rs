//! One capture from hotkey to clipboard.
//!
//! The overlay goes up first (it is excluded from capture), the capture runs in the background,
//! and the UI thread never blocks on it: input is handled from the first frame, and the frozen
//! image replaces the live dimmed desktop as soon as every monitor's frame has arrived.

use std::time::{Duration, Instant};

use snapr_annotate::Rgba;
use snapr_capture::readback::{self, Mapped};
use snapr_capture::{monitors, toplevel, Canvas, CaptureJob, Gpu};
use snapr_core::{Desktop, Point, Rect, Selection, SelectionEvent, SelectionOutcome};
use snapr_overlay::{Overlay, OverlayEvent};
use snapr_settings::{Saver, Settings};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use crate::pixels::to_image;
use crate::toast::Toast;
use crate::trace::{ms, Timings, Trace};

/// How long to wait for the screen capture before giving up.
const CAPTURE_TIMEOUT: Duration = Duration::from_millis(1500);
/// Logical pixels the pointer must travel before a press becomes a drag.
const DRAG_THRESHOLD: f32 = 4.0;

struct Session {
    selection: Selection,
    desktop: Desktop,
    job: Option<CaptureJob>,
    canvas: Option<Canvas>,
    t_overlay: Instant,
    timings: Timings,
}

pub struct App {
    owner: HWND,
    gpu: Option<Gpu>,
    overlay: Overlay,
    session: Option<Session>,
    trace: Trace,
    toast: Toast,
    /// The editor thread, started the first time a toast is clicked.
    editors: Option<snapr_editor::Editors>,
    /// What editors start with (palette, width, auto-save of edits).
    editor_config: snapr_editor::Config,
    /// The auto-save writer, when auto-save is on.
    saver: Option<Saver>,
}

impl App {
    pub fn new(
        owner: HWND,
        trace: Trace,
        toast_clicked: u32,
        settings: &Settings,
        saver: Option<Saver>,
    ) -> windows_core::Result<Self> {
        let gpu = Gpu::new()?;
        let mut overlay = Overlay::new()?;
        // Warm up now so the first hotkey press is as fast as the rest.
        overlay.prepare(&gpu, &monitors::current().0)?;
        let toast = Toast::new(owner, toast_clicked)?;
        trim_memory();
        Ok(Self {
            owner,
            gpu: Some(gpu),
            overlay,
            session: None,
            trace,
            toast,
            editors: None,
            editor_config: snapr_editor::Config {
                palette: settings
                    .palette
                    .iter()
                    .map(|c| Rgba(c[0], c[1], c[2], c[3]))
                    .collect(),
                width: settings.width,
                saver: saver.clone(),
            },
            saver,
        })
    }

    /// Hotkey pressed: show the overlay at once and start the capture behind it.
    pub fn begin(&mut self) {
        if self.session.is_some() {
            return;
        }
        // Input left over from the previous session must not reach this one.
        self.overlay.take_events();
        // The old toast would sit on top of the overlay and catch clicks meant for it.
        self.toast.hide();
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
        let t_ready = Instant::now();
        let shown = self.overlay.show(&gpu, &desktop);
        self.gpu = Some(gpu.clone());
        shown?;
        let t_overlay = Instant::now();
        let wake = crate::host::frame_waker(self.owner);
        let job = CaptureJob::start(&gpu, &desktop, &handles, wake)?;
        let threshold = desktop
            .monitors()
            .iter()
            .find(|m| m.primary)
            .map_or(4, |m| m.px(DRAG_THRESHOLD));
        // After the overlay is up and the capture started, so neither waits for this.
        let mut selection = Selection::new(desktop.clone(), threshold);
        selection.set_windows(toplevel::visible_windows(std::process::id()));
        let mut at = POINT::default();
        // SAFETY: plain query with a valid out pointer.
        if unsafe { GetCursorPos(&mut at) }.is_ok() {
            selection.handle(SelectionEvent::Move(Point::new(at.x, at.y)));
            let _ = self.overlay.draw(selection.highlight());
        }
        self.session = Some(Session {
            selection,
            desktop,
            job: Some(job),
            canvas: None,
            t_overlay,
            timings: Timings {
                hotkey_to_overlay_ms: ms(t_overlay - t0),
                prepare_ms: ms(t_ready - t0),
                ..Default::default()
            },
        });
        crate::host::start_watchdog(self.owner, CAPTURE_TIMEOUT);
        Ok(())
    }

    /// The watchdog fired: if the capture still has not delivered every monitor, give up
    /// rather than leave a dimmed, unfocused overlay over the screen.
    pub fn on_watchdog(&mut self) {
        crate::host::stop_watchdog(self.owner);
        if self.session.as_ref().is_some_and(|s| s.job.is_some()) {
            self.abort();
            crate::host::warn("Screen capture did not respond. Please try again.");
        }
    }

    /// A monitor frame arrived: freeze the overlay once all of them are in.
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
                let shown = self
                    .overlay
                    .set_canvas(&canvas)
                    .and_then(|_| self.overlay.draw(rect));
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

    /// Feeds overlay input to the selection; finishes the capture when the user is done.
    pub fn pump(&mut self) {
        for event in self.overlay.take_events() {
            let Some(s) = self.session.as_mut() else {
                continue;
            };
            let sel_event = match event {
                OverlayEvent::Selection(e) => e,
                OverlayEvent::DisplayChanged => SelectionEvent::Cancel,
            };
            match s.selection.handle(sel_event) {
                SelectionOutcome::Pending => {
                    let rect = s.selection.highlight();
                    let _ = self.overlay.draw(rect);
                }
                SelectionOutcome::Region(r) => self.finish(Some(r)),
                SelectionOutcome::Cancelled => self.finish(None),
            }
        }
    }

    fn finish(&mut self, region: Option<Rect>) {
        let t_up = Instant::now();
        crate::host::stop_watchdog(self.owner);
        let stats = self.overlay.stats();
        self.overlay.hide();
        let Some(mut s) = self.session.take() else {
            return;
        };
        let mut copied = None;
        if let (Some(r), Some(gpu)) = (region, self.gpu.clone()) {
            // Released before every frame arrived (a very fast drag): wait for them now.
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
        // Only now, with the image already on the clipboard, copy it out for the toast.
        if let Some(img) = copied.as_ref().and_then(to_image) {
            if let Some(saver) = &self.saver {
                saver.save(img.clone(), snapr_editor::default_name(""));
            }
            let mut at = POINT::default();
            // SAFETY: plain query with a valid out pointer.
            let _ = unsafe { GetCursorPos(&mut at) };
            self.toast.show(img, at);
        }
        drop(copied);
        // Clearing waits for a vertical blank, so it runs after the copy, not before.
        self.overlay.reset();
        s.timings.frames = stats.frames;
        s.timings.max_frame_ms = stats.max_frame_ms;
        self.trace.record(&s.timings);
        drop(s);
        trim_memory();
    }

    fn copy(
        &self,
        gpu: &Gpu,
        canvas: &Canvas,
        desktop: &Desktop,
        r: Rect,
    ) -> windows_core::Result<Option<Mapped>> {
        let Some(on_canvas) = desktop.to_canvas(r) else {
            return Ok(None);
        };
        let mapped = readback::read_region(gpu, canvas, on_canvas)?;
        let view = mapped.view();
        let whole = Rect::from_size(0, 0, view.width as i32, view.height as i32);
        snapr_clipboard::copy_image(self.owner, view, whole)?;
        Ok(Some(mapped))
    }

    /// The toast was clicked: open its image in an editor, starting the editor thread the
    /// first time.
    pub fn on_toast_clicked(&mut self) {
        let Some(img) = self.toast.take_clicked() else {
            return;
        };
        let config = &self.editor_config;
        self.editors
            .get_or_insert_with(|| snapr_editor::Editors::start(config.clone()))
            .open(img);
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
fn trim_memory() {
    // SAFETY: (usize::MAX, usize::MAX) asks Windows to trim this process's working set.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}
