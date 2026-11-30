//! Host window (Win32 + DX11 + egui loop) for the Setup Wizard and Settings window.

use std::time::{Duration, Instant};

use egui::ViewportId;
use snapr_settings::{write_commented_defaults_if_missing, FileFingerprint, Settings};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOWNORMAL,
};

use crate::gfx::{Gpu, Surface};
use crate::prefs_bridge::{commit_setup, PrefsHost, PrefsPage};
use crate::prefs_keys::KeyManagerState;
use crate::prefs_ui::{self, SettingsState};
use crate::setup_ui::{self, SetupState};
use crate::view::Status;
use crate::{cursor, ms, place, tokens, ui, win, Report, Reporter};

pub struct PrefsView {
    pub hwnd: HWND,
    page: PrefsPage,
    host: PrefsHost,
    settings: Settings,
    fingerprint: Option<FileFingerprint>,
    setup: SetupState,
    prefs: SettingsState,
    km: KeyManagerState,
    ctx: egui::Context,
    renderer: egui_directx11::Renderer,
    surface: Surface,
    start: Instant,
    next_paint: Option<Instant>,
    shown: bool,
    opened: Option<(Instant, bool)>,
    report: Option<Reporter>,
    thai: bool,
    /// Something that went wrong while closing, for the runner to show.
    pub close_problem: Option<String>,
}

fn destroy_on_err<T>(hwnd: HWND, r: windows61::core::Result<T>) -> windows::core::Result<T> {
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
        let hwnd = win::create(title_for(page, thai), place::centered(780.0, 560.0))?;
        place::dark_title(hwnd);
        let surface = destroy_on_err(hwnd, Surface::new(gpu, hwnd, win::client_size(hwnd)))?;
        let renderer = destroy_on_err(hwnd, egui_directx11::Renderer::new(&gpu.device))?;
        let ctx = egui::Context::default();
        tokens::apply_a2(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        ui::install_fonts(&ctx);

        let settings = host.settings.clone();
        let fingerprint = host.fingerprint;
        let setup = SetupState::new(&host);
        let prefs = SettingsState::new(&host);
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
            ctx,
            renderer,
            surface,
            start: Instant::now(),
            next_paint: Some(Instant::now()),
            shown: false,
            opened: Some(opened),
            report,
            thai,
            close_problem: None,
        })
    }

    pub fn focus(&mut self, page: PrefsPage, host: PrefsHost) {
        self.page = page;
        self.host = host;
        self.settings = self.host.settings.clone();
        self.fingerprint = self.host.fingerprint;
        self.prefs.startup_state = (self.host.refresh_startup)();
        self.setup.startup_state = self.prefs.startup_state.clone();
        self.prefs.apps = (self.host.open_apps)();
        self.setup.apps = self.prefs.apps.clone();
        self.km.refresh_probes(&self.settings, &self.host);
        // SAFETY: bringing our own preferences window to front.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
        win::with_inbox(self.hwnd, |ib| ib.dirty = true);
    }

    pub fn next_paint(&self) -> Option<Instant> {
        if win::with_inbox(self.hwnd, |ib| ib.dirty || ib.close) {
            return Some(Instant::now());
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
        self.km
            .process_raw_keys(&ib.raw_keys, &mut self.settings, &self.host);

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
        let frame = egui::Frame::new()
            .fill(tokens::GROUND)
            .inner_margin(egui::Margin::same(16));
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
        Status::Open
    }

    fn draw_body(&mut self, ui: &mut egui::Ui) -> bool {
        match self.page {
            PrefsPage::Setup => self.draw_setup(ui),
            PrefsPage::Settings => {
                let (close, _) = prefs_ui::show(
                    ui,
                    self.hwnd,
                    &mut self.settings,
                    &mut self.fingerprint,
                    &mut self.prefs,
                    &mut self.km,
                    &self.host,
                    self.thai,
                );
                if let Some(next) = self.prefs.switch_to.take() {
                    self.page = next;
                    self.setup = SetupState::new(&self.host);
                }
                close
            }
        }
    }

    fn draw_setup(&mut self, ui: &mut egui::Ui) -> bool {
        if !setup_ui::show(
            ui,
            self.hwnd,
            &mut self.settings,
            &mut self.setup,
            &mut self.km,
            &self.host,
            self.thai,
        ) {
            return false;
        }
        match commit_setup(
            &self.host,
            &mut self.settings,
            &mut self.fingerprint,
            self.setup.start_with_windows,
            &self.setup.startup_state,
            self.thai,
        ) {
            Ok(()) => {
                self.setup.finished = true;
                true
            }
            Err(e) => {
                self.setup.error = Some(e);
                false
            }
        }
    }

    fn after_frame(&mut self, gpu: &Gpu, out: egui::FullOutput, ppp: f32) {
        let (rout, platform, viewports) = egui_directx11::split_output(out);
        for cmd in &platform.commands {
            if let egui::OutputCommand::CopyText(t) = cmd {
                let _ = snapr_clipboard::copy_text(self.hwnd, t);
            }
        }
        let cur = cursor::cursor(platform.cursor_icon);
        win::with_inbox(self.hwnd, |ib| ib.cursor = cur);
        if let Ok(rtv) = self.surface.target(gpu) {
            // SAFETY: clearing live swap chain render target on immediate context.
            unsafe {
                gpu.context
                    .ClearRenderTargetView(&rtv, &[0.094, 0.094, 0.106, 1.0])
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
        if self.page == PrefsPage::Setup && !self.setup.finished {
            if let Some(p) = &self.host.settings_path {
                if let Err(e) = write_commented_defaults_if_missing(p) {
                    self.close_problem = Some(format!("Could not save the settings file: {e}"));
                }
            }
        }
        // SAFETY: destroying our own window on its owning thread.
        let _ = unsafe { DestroyWindow(self.hwnd) };
        win::forget(self.hwnd);
    }
}

fn title_for(page: PrefsPage, thai: bool) -> &'static str {
    match (page, thai) {
        (PrefsPage::Setup, true) => "snapr — ตั้งค่าเริ่มต้น",
        (PrefsPage::Setup, false) => "snapr — Setup",
        (PrefsPage::Settings, true) => "snapr — ตั้งค่า",
        (PrefsPage::Settings, false) => "snapr — Settings",
    }
}
