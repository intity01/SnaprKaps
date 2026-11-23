//! One editor window: its document, egui context, canvas texture and swap chain.

use std::time::{Duration, Instant};

use egui::{ColorImage, TextureHandle, TextureOptions, ViewportId};
use snapr_annotate::canvas::{Canvas, Dirty};
use snapr_annotate::{export, Editor, Fonts, Image, Rgba, Shape};
use snapr_settings::Saver;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, ShowWindow, SW_SHOWNORMAL};

use crate::gfx::{Gpu, Surface};
use crate::stroke::{primary, Stroke};
use crate::ui::{self, TextBox};
use crate::win;
use crate::{ms, Config, Report, Reporter};

pub struct View {
    pub hwnd: HWND,
    pub base: Image,
    pub ed: Editor,
    pub fonts: Option<std::rc::Rc<Fonts>>,
    pub text: Option<TextBox>,
    /// A short status message ("Copied") and when it disappears.
    pub note: Option<(String, Instant)>,
    pub palette: Vec<Rgba>,
    pub saver: Option<Saver>,
    ctx: egui::Context,
    renderer: egui_directx11::Renderer,
    surface: Surface,
    canvas: Option<TextureHandle>,
    /// The canvas pixels on the CPU, kept so new shapes can be drawn on top.
    cpu: Option<Canvas>,
    rendered: Option<(u64, Option<usize>)>,
    start: Instant,
    next_paint: Option<Instant>,
    shown: bool,
    /// When the window was asked for, and whether it is the first since the thread started;
    /// taken when the first frame is shown.
    opened: Option<(Instant, bool)>,
    report: Option<Reporter>,
    stroke: Option<Stroke>,
    /// Time the last frame spent in `Present`.
    presenting: Duration,
}

pub enum Status {
    Open,
    Closed,
}

impl View {
    pub fn open(
        gpu: &Gpu,
        base: Image,
        fonts: Option<std::rc::Rc<Fonts>>,
        config: &Config,
        outer: RECT,
        opened: (Instant, bool),
    ) -> windows::core::Result<Self> {
        let hwnd = win::create("snapr", outer)?;
        let surface = Surface::new(gpu, hwnd, win::client_size(hwnd)).map_err(|e| {
            windows::core::Error::new(windows::core::HRESULT(e.code().0), e.message())
        })?;
        let renderer = egui_directx11::Renderer::new(&gpu.device).map_err(|e| {
            windows::core::Error::new(windows::core::HRESULT(e.code().0), e.message())
        })?;
        let ctx = egui::Context::default();
        phantom_kit::theme::apply_theme(&ctx);
        ui::install_fonts(&ctx);
        let mut ed = Editor::new(base.width, base.height);
        if let Some(c) = config.palette.first() {
            ed.color = *c;
        }
        ed.width = config.width;
        Ok(Self {
            hwnd,
            base,
            ed,
            fonts,
            text: None,
            note: None,
            palette: config.palette.clone(),
            saver: config.saver.clone(),
            ctx,
            renderer,
            surface,
            canvas: None,
            cpu: None,
            rendered: None,
            start: Instant::now(),
            next_paint: Some(Instant::now()),
            shown: false,
            opened: Some(opened),
            report: config.report.clone(),
            stroke: None,
            presenting: Duration::ZERO,
        })
    }

    /// When this window next wants to paint, if it does.
    pub fn next_paint(&self) -> Option<Instant> {
        let dirty = win::with_inbox(self.hwnd, |ib| ib.dirty || ib.close);
        if dirty {
            Some(Instant::now())
        } else {
            self.next_paint
        }
    }

    /// The canvas texture, rendered again when the document changed. A text shape being
    /// edited is hidden: the text box shows it instead.
    pub fn canvas(&mut self) -> TextureHandle {
        let editing = self.text.as_ref().and_then(|t| t.index);
        let key = (self.ed.revision, editing);
        if self.rendered != Some(key) || self.canvas.is_none() {
            let mut shapes = self.ed.doc.shapes.clone();
            if let Some(i) = editing {
                if let Some(Shape::Text { text, .. }) = shapes.get_mut(i) {
                    text.clear();
                }
            }
            let fonts = self.fonts.as_deref();
            // Only the shapes added on top are drawn, and only their area is uploaded.
            let dirty = match &mut self.cpu {
                Some(c) => c.update(&self.base, &shapes, fonts),
                None => {
                    self.cpu = Some(Canvas::new(&self.base, &shapes, fonts));
                    Dirty::All
                }
            };
            let cpu = self.cpu.as_ref().expect("set just above");
            let (w, h) = (cpu.width(), cpu.height());
            let opts = TextureOptions::LINEAR;
            let image = |x, y, w: u32, h: u32| {
                ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &cpu.rgba(x, y, w, h))
            };
            match (&mut self.canvas, dirty) {
                (Some(_), Dirty::None) => {}
                (Some(t), Dirty::Area { x, y, w, h }) => {
                    t.set_partial([x as usize, y as usize], image(x, y, w, h), opts)
                }
                (Some(t), Dirty::All) => t.set(image(0, 0, w, h), opts),
                (None, _) => {
                    let all = image(0, 0, w, h);
                    self.canvas = Some(self.ctx.load_texture("canvas", all, opts))
                }
            }
            self.rendered = Some(key);
        }
        self.canvas.clone().expect("set just above")
    }

    /// The image as it would be exported now.
    pub fn exported(&self) -> Image {
        export::export(&self.base, &self.ed.doc, self.fonts.as_deref())
    }

    pub fn paint(&mut self, gpu: &Gpu) -> Status {
        let t0 = Instant::now();
        let ib = win::with_inbox(self.hwnd, std::mem::take);
        if ib.close {
            // SAFETY: destroying our own window on its thread.
            let _ = unsafe { DestroyWindow(self.hwnd) };
            win::forget(self.hwnd);
            return Status::Closed;
        }
        if let Some(size) = ib.resized {
            let _ = self.surface.resize(size);
        }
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
        let paste = raw.events.iter().any(|e| {
            matches!(e, egui::Event::Key { key: egui::Key::V, pressed: true, modifiers, .. }
                if modifiers.command)
        });
        if paste {
            if let Some(t) = snapr_clipboard::read_text(self.hwnd) {
                raw.events.push(egui::Event::Paste(t));
            }
        }

        let (down, up) = primary(&raw.events);
        if down && self.report.is_some() {
            self.stroke = Some(Stroke::new(t0));
        }

        let ctx = self.ctx.clone();
        let out = ctx.run(raw, |ctx| ui::frame(self, ctx));
        self.after_frame(gpu, out, ppp);
        self.track_stroke(t0, up);
        Status::Open
    }

    fn track_stroke(&mut self, t0: Instant, up: bool) {
        if let Some(s) = self.stroke.as_mut() {
            s.frame(t0, self.presenting);
        }
        if up {
            if let (Some(s), Some(r)) = (self.stroke.take(), &self.report) {
                r(s.report());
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
        let cursor = win::cursor(platform.cursor_icon);
        win::with_inbox(self.hwnd, |ib| ib.cursor = Some(cursor));
        if let Ok(rtv) = self.surface.target(gpu) {
            // SAFETY: clearing a live render target on the device's immediate context.
            unsafe {
                gpu.context
                    .ClearRenderTargetView(&rtv, &[0.094, 0.094, 0.106, 1.0])
            };
            let _ = self
                .renderer
                .render(&gpu.context, &rtv, &self.ctx, rout, ppp);
            let t = Instant::now();
            let _ = self.surface.present();
            self.presenting = t.elapsed();
        }
        if !self.shown {
            // SAFETY: showing our own window after its first frame is ready.
            let _ = unsafe { ShowWindow(self.hwnd, SW_SHOWNORMAL) };
            self.shown = true;
            if let (Some((t, cold)), Some(r)) = (self.opened.take(), &self.report) {
                r(Report::FirstFrame {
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
        if let Some((_, until)) = &self.note {
            let until = *until;
            if Instant::now() >= until {
                self.note = None;
            } else {
                self.next_paint = Some(self.next_paint.map_or(until, |n| n.min(until)));
            }
        }
    }
}
