//! One editor window: its document, egui context, canvas texture and swap chain.

use std::time::{Duration, Instant};

use egui::{ColorImage, TextureHandle, TextureOptions, ViewportId};
use snapr_annotate::{export, Editor, Fonts, Image, Rgba, Shape};
use snapr_settings::Saver;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, ShowWindow, SW_SHOWNORMAL};

use crate::gfx::{Gpu, Surface};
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
    rendered: Option<(u64, Option<usize>)>,
    start: Instant,
    next_paint: Option<Instant>,
    shown: bool,
    /// When the window was asked for, and whether it is the first since the thread started;
    /// taken when the first frame is shown.
    opened: Option<(Instant, bool)>,
    report: Option<Reporter>,
    stroke: Option<Stroke>,
}

/// Frame times while the primary button is held.
struct Stroke {
    frames: u32,
    max_frame: Duration,
    max_gap: Duration,
    last: Instant,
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
            rendered: None,
            start: Instant::now(),
            next_paint: Some(Instant::now()),
            shown: false,
            opened: Some(opened),
            report: config.report.clone(),
            stroke: None,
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
            let mut doc = self.ed.doc.clone();
            doc.crop = None;
            if let Some(i) = editing {
                if let Some(Shape::Text { text, .. }) = doc.shapes.get_mut(i) {
                    text.clear();
                }
            }
            let img = export::render(&self.base, &doc, self.fonts.as_deref());
            let color = ColorImage::from_rgba_unmultiplied(
                [img.width as usize, img.height as usize],
                &img.to_rgba(),
            );
            match &mut self.canvas {
                Some(t) => t.set(color, TextureOptions::LINEAR),
                None => {
                    self.canvas = Some(self.ctx.load_texture(
                        "canvas",
                        color,
                        TextureOptions::LINEAR,
                    ))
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
            self.stroke = Some(Stroke {
                frames: 0,
                max_frame: Duration::ZERO,
                max_gap: Duration::ZERO,
                last: t0,
            });
        }

        let ctx = self.ctx.clone();
        let out = ctx.run(raw, |ctx| ui::frame(self, ctx));
        self.after_frame(gpu, out, ppp);
        self.track_stroke(t0, up);
        Status::Open
    }

    fn track_stroke(&mut self, t0: Instant, up: bool) {
        let Some(s) = self.stroke.as_mut() else {
            return;
        };
        if s.frames > 0 {
            s.max_gap = s.max_gap.max(t0 - s.last);
        }
        s.frames += 1;
        s.max_frame = s.max_frame.max(t0.elapsed());
        s.last = t0;
        if up {
            if let (Some(s), Some(r)) = (self.stroke.take(), &self.report) {
                r(Report::Stroke {
                    frames: s.frames,
                    max_frame_ms: ms(s.max_frame),
                    max_gap_ms: ms(s.max_gap),
                });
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
            let _ = self.surface.present();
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

/// Whether the primary button went down and up among `events`.
fn primary(events: &[egui::Event]) -> (bool, bool) {
    let mut down = false;
    let mut up = false;
    for e in events {
        if let egui::Event::PointerButton {
            button: egui::PointerButton::Primary,
            pressed,
            ..
        } = e
        {
            if *pressed {
                down = true;
            } else {
                up = true;
            }
        }
    }
    (down, up)
}
