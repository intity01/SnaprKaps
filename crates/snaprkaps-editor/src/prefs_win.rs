//! Host window (Win32 + DX11 + egui loop) for the Setup Wizard and Settings window.

use std::time::{Duration, Instant};

use egui::ViewportId;
use snaprkaps_settings::{write_commented_defaults_if_missing, FileFingerprint, Settings};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOWNORMAL,
};

use crate::gfx::{Gpu, Surface};
use crate::prefs_bridge::{PrefsHost, PrefsPage};
use crate::prefs_keys::KeyManagerState;
use crate::prefs_ui::{self, titlebar, SettingsState};
use crate::record_hook::Recorder;
use crate::setup_ui::SetupState;
use crate::view::Status;
use crate::{cursor, ms, place, tokens, win, Report, Reporter};

#[path = "prefs_win_setup.rs"]
mod setup_page;

pub struct PrefsView {
    pub hwnd: HWND,
    page: PrefsPage,
    host: PrefsHost,
    settings: Settings,
    fingerprint: Option<FileFingerprint>,
    setup: SetupState,
    prefs: SettingsState,
    km: KeyManagerState,
    recorder: Recorder,
    ctx: egui::Context,
    renderer: egui_directx11::Renderer,
    surface: Surface,
    start: Instant,
    next_paint: Option<Instant>,
    shown: bool,
    opened: Option<(Instant, bool)>,
    report: Option<Reporter>,
    thai: bool,
    /// Windows' glass is behind the window, so its empty parts are see-through.
    glass: bool,
    /// Something that went wrong while closing, for the runner to show.
    pub close_problem: Option<String>,
}

pub(crate) fn destroy_on_err<T>(
    hwnd: HWND,
    r: windows61::core::Result<T>,
) -> windows::core::Result<T> {
    r.map_err(|e| {
        // SAFETY: `hwnd` was just created and is not owned yet.
        let _ = unsafe { DestroyWindow(hwnd) };
        win::forget(hwnd);
        windows::core::Error::new(windows::core::HRESULT(e.code().0), e.message())
    })
}

impl PrefsView {
    pub fn open(
        gpu: &Gpu,
        page: PrefsPage,
        host: PrefsHost,
        opened: (Instant, bool),
        report: Option<Reporter>,
    ) -> windows::core::Result<Self> {
        let thai = place::thai_ui();
        let hwnd = win::create(title_for(page, thai), size_for(page))?;
        let solid = prefs_ui::window_fill_over(tokens::GROUND);
        place::dark_title(hwnd, solid, tokens::TEXT);
        titlebar::no_maximise(hwnd);
        let glass = place::glass(hwnd) && titlebar::take_over(hwnd);
        let surface = destroy_on_err(hwnd, Surface::new(gpu, hwnd, win::client_size(hwnd)))?;
        let renderer = destroy_on_err(hwnd, egui_directx11::Renderer::new(&gpu.device))?;
        let ctx = egui::Context::default();
        tokens::apply_a2(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        prefs_ui::fonts::apply(&ctx);

        let settings = host.settings.clone();
        let fingerprint = host.fingerprint;
        let setup = SetupState::new(&host);
        let mut prefs = SettingsState::new(&host);
        prefs.own_title = glass;
        let mut km = KeyManagerState::default();
        km.refresh_probes(&settings, &host);

        Ok(Self {
            hwnd,
            page,
            host,
            settings,
            fingerprint,
            setup,
            prefs,
            km,
            recorder: Recorder::default(),
            ctx,
            renderer,
            surface,
            start: Instant::now(),
            next_paint: Some(Instant::now()),
            shown: false,
            opened: Some(opened),
            report,
            thai,
            glass,
            close_problem: None,
        })
    }

    /// Opening again only brings the window up: its page and unsaved edits stay.
    pub fn focus(&mut self) {
        self.prefs.startup_state = (self.host.refresh_startup)();
        self.setup.startup_state = self.prefs.startup_state.clone();
        self.prefs.apps = (self.host.open_apps)();
        self.prefs.picks = (self.host.record_picks)();
        if let Some(tab) = prefs_ui::take_requested_tab() {
            self.prefs.tab = tab;
        }
        self.setup.apps = self.prefs.apps.clone();
        // SAFETY: bringing our own preferences window to front.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
        win::with_inbox(self.hwnd, |ib| ib.dirty = true);
    }

    pub fn next_paint(&self) -> Option<Instant> {
        if self.recorder.pending() || win::with_inbox(self.hwnd, |ib| ib.dirty || ib.close) {
            return Some(self.start);
        }
        let poll = (self.km.try_slot.is_some() || self.km.try_heard_at.is_some())
            .then(|| Instant::now() + Duration::from_millis(75));
        match (self.next_paint, poll) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    pub fn paint(&mut self, gpu: &Gpu) -> Status {
        let ib = win::with_inbox(self.hwnd, std::mem::take);
        if ib.close {
            self.cleanup_on_close();
            return Status::Closed;
        }
        if let Some(size) = ib.resized {
            let _ = self.surface.resize(size);
        }
        let mut keys = self.recorder.take();
        keys.extend_from_slice(&ib.raw_keys);
        self.km
            .process_raw_keys(&keys, &mut self.settings, &self.host, self.thai);

        let ppp = win::dpi(self.hwnd) as f32 / 96.0;
        let (w, h) = self.surface.size;
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(w as f32 / ppp, h as f32 / ppp),
            )),
            time: Some(self.start.elapsed().as_secs_f64()),
            events: ib.events,
            focused: ib.focused.unwrap_or(true),
            ..Default::default()
        };
        raw.viewports
            .entry(ViewportId::ROOT)
            .or_default()
            .native_pixels_per_point = Some(ppp);

        let mut close_now = false;
        let ctx = self.ctx.clone();
        let frame = egui::Frame::new();
        let out = ctx.run(raw, |ctx| {
            egui::CentralPanel::default()
                .frame(frame)
                .show(ctx, |ui| close_now = self.draw_body(ui));
        });

        if close_now {
            self.cleanup_on_close();
            return Status::Closed;
        }
        self.after_frame(gpu, out, ppp);
        self.recorder.sync(self.km.recording.is_some(), self.hwnd);
        Status::Open
    }

    fn draw_body(&mut self, ui: &mut egui::Ui) -> bool {
        match self.page {
            PrefsPage::Setup => self.draw_setup_page(ui),
            PrefsPage::Settings => {
                prefs_ui::show(
                    ui,
                    self.hwnd,
                    &mut self.settings,
                    &mut self.fingerprint,
                    &mut self.prefs,
                    &mut self.km,
                    &self.host,
                );
                if let Some(next) = self.prefs.switch_to.take() {
                    self.go_to(next);
                }
                false
            }
        }
    }

    fn after_frame(&mut self, gpu: &Gpu, out: egui::FullOutput, ppp: f32) {
        let (rout, platform, viewports) = egui_directx11::split_output(out);
        for cmd in &platform.commands {
            if let egui::OutputCommand::CopyText(t) = cmd {
                let _ = snaprkaps_clipboard::copy_text(self.hwnd, t);
            }
        }
        let cur = cursor::cursor(platform.cursor_icon);
        win::with_inbox(self.hwnd, |ib| ib.cursor = cur);
        if let Ok(rtv) = self.surface.target(gpu) {
            // SAFETY: clearing live swap chain render target on immediate context.
            unsafe {
                gpu.context
                    .ClearRenderTargetView(&rtv, &prefs_ui::clear_color(self.glass))
            };
            let _ = self
                .renderer
                .render(&gpu.context, &rtv, &self.ctx, rout, ppp);
            let _ = self.surface.present();
        }
        if !self.shown {
            // SAFETY: showing our own preferences window after its first frame.
            let _ = unsafe { ShowWindow(self.hwnd, SW_SHOWNORMAL) };
            self.shown = true;
            if let (Some((t, cold)), Some(r)) = (self.opened.take(), &self.report) {
                r(Report::SettingsFirstFrame {
                    ms: ms(t.elapsed()),
                    cold,
                });
            }
        }
        let delay = viewports.get(&ViewportId::ROOT).map(|v| v.repaint_delay);
        self.next_paint = match delay {
            Some(d) if d < Duration::from_secs(3600) => Some(Instant::now() + d),
            _ => None,
        };
    }

    fn cleanup_on_close(&mut self) {
        (self.host.arm_try)(None);
        self.recorder.sync(false, self.hwnd);
        if self.page == PrefsPage::Setup && !self.setup.finished {
            if let Some(p) = &self.host.settings_path {
                if let Err(e) = write_commented_defaults_if_missing(p) {
                    let what = place::pick("บันทึกไฟล์ตั้งค่าไม่ได้", "Could not save the settings file");
                    self.close_problem = Some(format!("{what}: {e}"));
                }
            }
        }
        // SAFETY: destroying our own window on its owning thread.
        let _ = unsafe { DestroyWindow(self.hwnd) };
        win::forget(self.hwnd);
    }
}

/// Setup's steps need the wider window; Settings has the board's size.
fn size_for(page: PrefsPage) -> windows::Win32::Foundation::RECT {
    match page {
        PrefsPage::Setup => place::centered(780.0, 640.0),
        PrefsPage::Settings => place::centered(740.0, 640.0),
    }
}

fn title_for(page: PrefsPage, thai: bool) -> &'static str {
    match (page, thai) {
        (PrefsPage::Setup, true) => "SnaprKaps — ตั้งค่าเริ่มต้น",
        (PrefsPage::Setup, false) => "SnaprKaps — Setup",
        (PrefsPage::Settings, true) => "SnaprKaps — ตั้งค่า",
        (PrefsPage::Settings, false) => "SnaprKaps — Settings",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_with_news_is_due_when_the_loop_looks() {
        let gpu = Gpu::new().expect("a Direct3D device");
        let (host, opened) = (crate::fields::tests::host(), (Instant::now(), false));
        let view = PrefsView::open(&gpu, PrefsPage::Settings, host, opened, None).expect("window");
        win::with_inbox(view.hwnd, |ib| ib.dirty = true);
        // The loop notes the time first and asks after: a later answer is never painted.
        let now = Some(Instant::now());
        assert!(view.next_paint() <= now && view.next_paint().is_some());
    }
}
