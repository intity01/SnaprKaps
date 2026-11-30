//! Settings, Setup Wizard, fullscreen, repeat-region, and reopen-last-editor actions.

use std::time::Instant;

use snapr_capture::readback::{self, Mapped};
use snapr_capture::{monitors, Canvas, CaptureJob, Gpu};
use snapr_core::{Desktop, Point, Rect};
use snapr_editor::{PrefsPage, SaveOutcome};
use snapr_settings::{FileFingerprint, Settings, WriteOutcome};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::{trim_memory, App, CAPTURE_TIMEOUT};
use crate::pixels::to_image;
use crate::{config, host, hotkey, prefs_rpc, tray};

impl App {
    pub fn open_settings(&mut self, page: PrefsPage) {
        let opened = Instant::now();
        let fp = self
            .settings_path
            .as_deref()
            .and_then(|p| snapr_settings::fingerprint(p).ok().flatten());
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
        host::warn("Could not open snapr settings window.");
    }

    pub fn apply_settings(
        &mut self,
        new_settings: Settings,
        fp: Option<FileFingerprint>,
        force: bool,
    ) -> Result<SaveOutcome, String> {
        hotkey::rebind_all(self.owner, &new_settings)?;

        let new_fp = if let Some(path) = &self.settings_path {
            if let Some(dir) = path.parent() {
                if let Err(e) = std::fs::create_dir_all(dir) {
                    let _ = hotkey::rebind_all(self.owner, &self.settings);
                    return Err(format!("Cannot create settings folder: {e}"));
                }
            }
            match snapr_settings::save_file(
                path,
                fp,
                force,
                &self.settings,
                &new_settings,
                host::thai_ui(),
            ) {
                Ok(WriteOutcome::Written(next_fp)) => {
                    next_fp.unwrap_or(FileFingerprint { len: 0, hash: 0 })
                }
                Ok(WriteOutcome::ExternalChange) => {
                    let _ = hotkey::rebind_all(self.owner, &self.settings);
                    return Ok(SaveOutcome::ExternalChange);
                }
                Err(e) => {
                    let _ = hotkey::rebind_all(self.owner, &self.settings);
                    return Err(e);
                }
            }
        } else {
            FileFingerprint { len: 0, hash: 0 }
        };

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
        self.settings = new_settings.clone();
        // The cached first-frame bar shows the old keys and options.
        self.initial_bar = None;
        tray::refresh(self.owner, host::WM_TRAY, &hotkey::hotkey_label());
        Ok(SaveOutcome::Saved {
            fingerprint: new_fp,
            settings: Box::new(new_settings),
        })
    }

    pub(super) fn copy(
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

    pub fn begin_fullscreen(&mut self) {
        if self.session.is_some() {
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
        self.capture_direct(&desktop, &handles, r);
    }

    pub fn begin_repeat(&mut self) {
        if self.session.is_some() {
            return;
        }
        let Some(r) = self.last_region else {
            self.begin();
            return;
        };
        let (desktop, handles) = monitors::current();
        if desktop.to_canvas(r).is_none() {
            self.begin();
            return;
        }
        self.capture_direct(&desktop, &handles, r);
    }

    pub fn open_last_in_editor(&mut self) {
        if let Some(img) = self.last_image.clone() {
            self.open_image_in_editor(img, Instant::now());
        }
    }

    fn capture_direct(
        &mut self,
        desktop: &snapr_core::Desktop,
        handles: &[snapr_capture::monitors::MonitorHandle],
        r: Rect,
    ) {
        let gpu = match self.gpu.take() {
            Some(g) if !g.is_lost() => g,
            _ => match Gpu::new() {
                Ok(g) => g,
                Err(e) => {
                    host::warn(&format!("Capture failed: {e}"));
                    return;
                }
            },
        };
        let wake = host::frame_waker(self.owner);
        let res = CaptureJob::start(&gpu, desktop, handles, wake)
            .and_then(|job| job.finish(CAPTURE_TIMEOUT))
            .and_then(|c| self.copy(&gpu, &c, desktop, r));
        self.gpu = Some(gpu);
        match res {
            Ok(Some(mapped)) => {
                if let Some(img) = to_image(&mapped) {
                    if let Some(saver) = &self.saver {
                        saver.save(img.clone(), snapr_editor::default_name(""));
                    }
                    self.last_region = Some(r);
                    self.last_image = Some(img.clone());
                    let mut at = POINT::default();
                    // SAFETY: plain query with a valid out pointer.
                    let _ = unsafe { GetCursorPos(&mut at) };
                    self.toast.show(img, at);
                }
            }
            Ok(None) => {}
            Err(e) => host::warn(&format!("Capture failed: {e}")),
        }
        trim_memory();
    }
}
