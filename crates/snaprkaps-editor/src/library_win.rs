//! Host window (Win32 + DX11 + egui loop) for the Offline Library Hub.

use std::path::Path;
use std::time::{Duration, Instant};

use egui::ViewportId;
use snaprkaps_annotate::frame::load_image;
use snaprkaps_annotate::Image;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, PostThreadMessageW, SetForegroundWindow, ShowWindow, SW_MINIMIZE, SW_RESTORE,
    SW_SHOWNORMAL,
};

use crate::gfx::{Gpu, Surface};
use crate::library_bridge::LibraryHost;
use crate::library_data::{scan_both, FilterKind, LibraryItem, MediaKind};
use crate::library_thumbs::ThumbPool;
use crate::library_ui::{self, LibraryAction, LibraryUiState};
use crate::prefs_bridge::saves;
use crate::prefs_win::destroy_on_err;
use crate::view::Status;
use crate::{cursor, output, place, prefs_tabs, prefs_ui, tokens, win};

pub struct LibraryView {
    pub hwnd: HWND,
    host: LibraryHost,
    items: Vec<LibraryItem>,
    thumbs: ThumbPool,
    ui: LibraryUiState,
    ctx: egui::Context,
    renderer: egui_directx11::Renderer,
    surface: Surface,
    start: Instant,
    next_paint: Option<Instant>,
    shown: bool,
    thai: bool,
    /// The settings saves this window has taken in.
    saves: u32,
}

impl LibraryView {
    pub fn open(gpu: &Gpu, host: LibraryHost) -> windows::core::Result<Self> {
        let thai = place::thai_ui();
        let title = if thai {
            "SnaprKaps — คลังงาน"
        } else {
            "SnaprKaps — Library"
        };
        let hwnd = win::create(title, place::centered(980.0, 640.0))?;
        place::dark_title(hwnd, tokens::GROUND, tokens::TEXT);
        let surface = destroy_on_err(hwnd, Surface::new(gpu, hwnd, win::client_size(hwnd)))?;
        let renderer = destroy_on_err(hwnd, egui_directx11::Renderer::new(&gpu.device))?;
        let ctx = egui::Context::default();
        tokens::apply_a2(&ctx);
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        install_fonts(&ctx);

        // SAFETY: reading the editor thread id on the editor thread so background decodes wake us.
        let tid = unsafe { GetCurrentThreadId() };
        let thumbs = ThumbPool::new(move || {
            // SAFETY: posting a wakeup message to the still-running editor thread.
            let _ = unsafe {
                PostThreadMessageW(tid, crate::WM_OPEN, Default::default(), Default::default())
            };
        });
        let items = scan_both(&host.folder, &host.clips_folder);
        Ok(Self {
            hwnd,
            host,
            items,
            thumbs,
            ui: LibraryUiState::default(),
            ctx,
            renderer,
            surface,
            start: Instant::now(),
            next_paint: Some(Instant::now()),
            shown: false,
            thai,
            saves: saves(),
        })
    }

    /// Refreshes the folder listing and brings the existing Library window to front.
    pub fn focus(&mut self, host: LibraryHost) {
        self.take_host(host);
        // SAFETY: bringing our own Library window to front.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(self.hwnd);
        }
        win::with_inbox(self.hwnd, |ib| ib.dirty = true);
    }

    fn take_host(&mut self, host: LibraryHost) {
        self.saves = saves();
        if self.host.folder != host.folder || self.host.clips_folder != host.clips_folder {
            self.thumbs.clear();
        }
        self.host = host;
        self.items = scan_both(&self.host.folder, &self.host.clips_folder);
        self.ui.confirm_delete = None;
    }

    pub fn next_paint(&self) -> Option<Instant> {
        if self.saves != saves() || win::with_inbox(self.hwnd, |ib| ib.dirty || ib.close) {
            // Already due: the loop took its time before it asked.
            return Some(self.start);
        }
        let thumb_poll = self
            .thumbs
            .has_pending()
            .then(|| Instant::now() + Duration::from_millis(50));
        let status_tick = self
            .ui
            .status
            .as_ref()
            .map(|(_, _, t)| *t + Duration::from_secs(3));
        [self.next_paint, thumb_poll, status_tick]
            .into_iter()
            .flatten()
            .min()
    }

    pub fn paint(&mut self, gpu: &Gpu) -> (Status, Option<Image>) {
        let ib = win::with_inbox(self.hwnd, std::mem::take);
        if ib.close {
            // SAFETY: destroying our own window cleanly on its owning thread.
            let _ = unsafe { DestroyWindow(self.hwnd) };
            win::forget(self.hwnd);
            return (Status::Closed, None);
        }
        if self.saves != saves() {
            let host = (self.host.latest)();
            self.take_host(host);
        }
        if let Some(size) = ib.resized {
            let _ = self.surface.resize(size);
        }
        let _ = self.thumbs.poll(&self.ctx);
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

        let mut action = None;
        let ctx = self.ctx.clone();
        let out = ctx.run(raw, |ctx| {
            action = library_ui::show(
                ctx,
                &self.host,
                &self.items,
                &mut self.thumbs,
                &mut self.ui,
                self.thai,
            );
        });
        let open_image = action.and_then(|act| self.handle_action(act));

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
                    .ClearRenderTargetView(&rtv, &[0.094, 0.094, 0.106, 1.0]);
            }
            let _ = self
                .renderer
                .render(&gpu.context, &rtv, &self.ctx, rout, ppp);
            let _ = self.surface.present();
        }
        if !self.shown {
            // SAFETY: showing our own Library window cleanly after its first frame.
            let _ = unsafe { ShowWindow(self.hwnd, SW_SHOWNORMAL) };
            self.shown = true;
        }
        let delay = viewports.get(&ViewportId::ROOT).map(|v| v.repaint_delay);
        self.next_paint = match delay {
            Some(d) if d < Duration::from_secs(3600) => Some(Instant::now() + d),
            _ => None,
        };
        (Status::Open, open_image)
    }

    fn set_status(&mut self, th: &str, en: &str, is_err: bool) {
        let msg = if self.thai { th } else { en }.to_string();
        self.ui.status = Some((msg, is_err, Instant::now()));
    }

    fn handle_action(&mut self, action: LibraryAction) -> Option<Image> {
        match action {
            LibraryAction::NewCapture => {
                // SAFETY: minimizing our own window so the overlay sees the desktop cleanly.
                let _ = unsafe { ShowWindow(self.hwnd, SW_MINIMIZE) };
                (self.host.new_capture)();
            }
            LibraryAction::NewRecord => {
                // SAFETY: minimizing our own window before starting screen recording selection.
                let _ = unsafe { ShowWindow(self.hwnd, SW_MINIMIZE) };
                (self.host.new_record)();
            }
            LibraryAction::OpenSettings => (self.host.open_settings)(),
            LibraryAction::OpenFileSettings => {
                prefs_ui::request_tab(prefs_tabs::FOLDER_TAB);
                (self.host.open_settings)();
            }
            LibraryAction::OpenFolder => {
                let folder = match self.ui.kind {
                    FilterKind::Recordings => &self.host.clips_folder,
                    _ => &self.host.folder,
                };
                if !folder.exists() {
                    let _ = std::fs::create_dir_all(folder);
                }
                (self.host.open_external)(folder);
            }
            LibraryAction::Refresh => {
                self.thumbs.clear();
                self.items = scan_both(&self.host.folder, &self.host.clips_folder);
                self.set_status("อัปเดตรายการแล้ว", "Library refreshed", false);
            }
            LibraryAction::EditImage(p) => match load_image(&p) {
                Some(img) => return Some(img),
                None => self.set_status("เปิดภาพนี้ไม่ได้", "Could not open this image", true),
            },
            LibraryAction::OpenExternal(p) => (self.host.open_external)(&p),
            LibraryAction::CopyItem(p, kind) => self.copy_item(&p, kind),
            LibraryAction::Reveal(p) => (self.host.reveal_in_explorer)(&p),
            LibraryAction::Trash(p) => match (self.host.trash_file)(&p) {
                Ok(()) => {
                    self.ui.confirm_delete = None;
                    self.items = scan_both(&self.host.folder, &self.host.clips_folder);
                    self.set_status("ย้ายลงถังขยะแล้ว", "Moved to Recycle Bin", false);
                }
                Err(e) => self.ui.status = Some((e, true, Instant::now())),
            },
        }
        None
    }

    fn copy_item(&mut self, path: &Path, kind: MediaKind) {
        let res = match kind {
            MediaKind::Image => load_image(path).map_or_else(
                || snaprkaps_clipboard::copy_file(self.hwnd, path).map_err(|e| e.message()),
                |img| output::copy(self.hwnd, &img),
            ),
            MediaKind::Gif | MediaKind::Video => {
                snaprkaps_clipboard::copy_file(self.hwnd, path).map_err(|e| e.message())
            }
        };
        match res {
            Ok(()) => self.set_status("คัดลอกไปยังคลิปบอร์ดแล้ว", "Copied to clipboard", false),
            Err(e) => self.ui.status = Some((e, true, Instant::now())),
        }
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(thai) = std::fs::read(r"C:\Windows\Fonts\LeelawUI.ttf") {
        fonts
            .font_data
            .insert("thai".into(), egui::FontData::from_owned(thai).into());
        for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(fam).or_default().push("thai".into());
        }
    }
    ctx.set_fonts(fonts);
}
