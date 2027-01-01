//! Settings, Setup Wizard, fullscreen, repeat-region, and reopen-last-editor actions.

use std::time::Instant;

use snaprkaps_annotate::Image;
use snaprkaps_capture::readback;
use snaprkaps_capture::{monitors, Canvas, CaptureJob, Gpu};
use snaprkaps_core::{Cut, Desktop, Point, Rect};
use snaprkaps_editor::{PrefsPage, SaveOutcome};
use snaprkaps_settings::{FileFingerprint, Settings, WriteOutcome};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::app_capture::live_gpu;
use super::deliver::Copied;
use super::{bar_view, trim_memory, App, CAPTURE_TIMEOUT};
use crate::trace::ms;
use crate::{config, host, hotkey, prefs_rpc, tray};

impl App {
    pub fn open_settings(&mut self, page: PrefsPage) {
        let opened = Instant::now();
        let fp = self
            .settings_path
            .as_deref()
            .and_then(|p| snaprkaps_settings::fingerprint(p).ok().flatten());
        let host_cb = prefs_rpc::build_host(
            self.owner,
            self.settings_path.clone(),
            self.settings.clone(),
            fp,
        );
        for _ in 0..2 {
            let Some(ed) = self.ensure_editors() else {
                return;
            };
            if ed.open_settings(page, host_cb.clone(), opened) {
                return;
            }
            self.editors = None;
        }
        host::warn(host::pick(
            "เปิดหน้าตั้งค่าของ SnaprKaps ไม่ได้",
            "Could not open the SnaprKaps settings window.",
        ));
    }

    pub fn open_library(&mut self) {
        let host_cb =
            prefs_rpc::build_library_host(self.owner, &self.settings, self.settings_path.clone());
        for _ in 0..2 {
            let Some(ed) = self.ensure_editors() else {
                return;
            };
            if ed.open_library(host_cb.clone()) {
                return;
            }
            self.editors = None;
        }
        host::warn(host::pick(
            "เปิดหน้าคลังงานของ SnaprKaps ไม่ได้",
            "Could not open the SnaprKaps Library window.",
        ));
    }

    pub fn apply_settings(
        &mut self,
        new_settings: Settings,
        fp: Option<FileFingerprint>,
        force: bool,
    ) -> Result<SaveOutcome, String> {
        let thai = host::thai_ui();
        let staged = hotkey::stage_rebind(self.owner, &new_settings, &self.settings, thai)?;
        let new_fp = match self.write_settings(&new_settings, fp, force, thai) {
            Ok(WriteOutcome::Written(next)) => next.unwrap_or(FileFingerprint { len: 0, hash: 0 }),
            Ok(WriteOutcome::ExternalChange) => {
                hotkey::abort(self.owner, staged);
                return Ok(SaveOutcome::ExternalChange);
            }
            Ok(WriteOutcome::Unreadable) => {
                hotkey::abort(self.owner, staged);
                return Ok(SaveOutcome::Unreadable);
            }
            Err(e) => {
                hotkey::abort(self.owner, staged);
                return Err(e);
            }
        };
        hotkey::commit(self.owner, staged);

        self.saver = config::make_saver(self.owner, config::WM_PROBLEM, &new_settings);
        self.editor_config = config::editor_config(
            &new_settings,
            self.saver.clone(),
            self.trace.editor_reporter(),
            Some(config::saved_hook(self.owner)),
            Some(config::problem_hook(self.owner)),
        );
        if let Some(ed) = &self.editors {
            ed.update_config(self.editor_config.clone());
        }
        crate::rec::set_countdown_seconds(new_settings.record.countdown_s);
        // Only a new sound choice replaces what the recording bar was last left at.
        let (new, old) = (&new_settings.record, &self.settings.record);
        if (new.system_audio, new.mic) != (old.system_audio, old.mic) {
            self.last_rec_audio = config::start_audio(new);
        }
        self.settings = new_settings.clone();
        self.sync_takeover();
        // The pre-drawn first-frame bar shows the old keys and options.
        self.prepare_first_bar();
        tray::refresh(self.owner, host::WM_TRAY, &hotkey::hotkey_label());
        Ok(SaveOutcome::Saved {
            fingerprint: new_fp,
            settings: Box::new(new_settings),
        })
    }

    fn write_settings(
        &self,
        new_settings: &Settings,
        fp: Option<FileFingerprint>,
        force: bool,
        thai: bool,
    ) -> Result<WriteOutcome, String> {
        let Some(path) = &self.settings_path else {
            return Ok(WriteOutcome::Written(None));
        };
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| {
                if thai {
                    format!("สร้างโฟลเดอร์ตั้งค่าไม่ได้: {e}")
                } else {
                    format!("Cannot create the settings folder: {e}")
                }
            })?;
        }
        snaprkaps_settings::save_file(path, fp, force, new_settings, thai)
    }

    pub(super) fn copy(
        &mut self,
        gpu: &Gpu,
        canvas: &Canvas,
        desktop: &Desktop,
        (r, cut): (Rect, Cut),
    ) -> windows_core::Result<Option<Copied>> {
        let Some(on_canvas) = desktop.to_canvas(r) else {
            return Ok(None);
        };
        let mapped = readback::read_region(gpu, canvas, on_canvas)?;
        self.put_on_clipboard(mapped, cut).map(Some)
    }

    pub fn begin_fullscreen(&mut self) {
        if self.session.is_some() || self.record.is_some() {
            return;
        }
        let (desktop, handles) = monitors::current();
        let mut at = POINT::default();
        // SAFETY: plain query with a valid out pointer.
        let _ = unsafe { GetCursorPos(&mut at) };
        let rect = desktop
            .monitor_at(Point::new(at.x, at.y))
            .map(|m| m.rect)
            .or_else(|| {
                desktop
                    .monitors()
                    .iter()
                    .find(|m| m.primary)
                    .map(|m| m.rect)
            });
        let Some(r) = rect else { return };
        self.capture_direct(&desktop, &handles, (r, Cut::Rect), true);
    }

    pub fn begin_repeat(&mut self) {
        if self.session.is_some() || self.record.is_some() {
            return;
        }
        let Some((r, cut)) = self.last_region else {
            self.begin();
            return;
        };
        let (desktop, handles) = monitors::current();
        if desktop.to_canvas(r).is_none() {
            self.begin();
            return;
        }
        self.capture_direct(&desktop, &handles, (r, cut), true);
    }

    pub fn open_last_in_editor(&mut self) {
        if let Some((img, cut)) = &self.last_image {
            let shot = (Image::clone(img), *cut);
            self.open_image_in_editor(shot, Instant::now());
        }
    }

    /// Captures `r` without the overlay; `repeatable` makes it the region to repeat.
    pub(super) fn capture_direct(
        &mut self,
        desktop: &snaprkaps_core::Desktop,
        handles: &[snaprkaps_capture::monitors::MonitorHandle],
        area: (Rect, Cut),
        repeatable: bool,
    ) {
        let gpu = match live_gpu(&mut self.gpu) {
            Ok(g) => g,
            Err(e) => {
                host::capture_failed(&e);
                return;
            }
        };
        let wake = host::frame_waker(self.owner);
        let res = CaptureJob::start(&gpu, desktop, handles, wake)
            .and_then(|job| job.finish(CAPTURE_TIMEOUT))
            .and_then(|c| self.copy(&gpu, &c, desktop, area));
        self.gpu = Some(gpu);
        match res {
            Ok(Some(copied)) => self.after_copy(copied, repeatable.then_some(area.0)),
            Ok(None) => {}
            Err(e) => host::capture_failed(&e),
        }
        trim_memory();
    }

    pub fn on_watchdog(&mut self) {
        host::stop_watchdog(self.owner);
        if self.session.as_ref().is_some_and(|s| s.job.is_some()) {
            self.abort();
            host::warn(host::pick(
                "การจับภาพหน้าจอไม่ตอบสนอง ลองอีกครั้ง",
                "Screen capture did not respond. Please try again.",
            ));
        }
    }

    pub fn on_frames(&mut self) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        let Some(job) = s.job.as_mut() else { return };
        match job.poll() {
            Ok(Some(canvas)) => {
                host::stop_watchdog(self.owner);
                s.job = None;
                s.timings.overlay_to_frozen_ms = ms(s.t_overlay.elapsed());
                let sel = bar_view::selection_view(s);
                let view = bar_view::bar_view(s, &self.settings);
                let shown = self
                    .overlay
                    .set_canvas(&canvas)
                    .and_then(|_| self.overlay.draw_styled(sel, view, s.bar_animate));
                s.canvas = Some(canvas);
                if self.takeover.is_some() {
                    crate::win_keys::claim_foreground();
                }
                self.overlay.activate();
                if let Err(e) = shown {
                    self.abort();
                    host::capture_failed(&e);
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.abort();
                host::capture_failed(&e);
            }
        }
    }

    /// The app is closing: a recording bar still open keeps its picks for the next start.
    pub fn on_quit(&mut self) {
        if let Some(ctrl) = self.record.take() {
            self.remember_bar_picks(&ctrl);
            self.record = Some(ctrl);
        }
    }
}
