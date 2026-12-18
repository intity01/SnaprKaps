//! One editor window: its document, egui context, canvas tiles and swap chain.

use std::time::{Duration, Instant};

use egui::ViewportId;
use snaprkaps_annotate::canvas::Canvas;
use snaprkaps_annotate::shape::RectF;
use snaprkaps_annotate::{export, Editor, Fonts, Image, Rgba, Zoom};
use snaprkaps_settings::Saver;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{DestroyWindow, ShowWindow, SW_SHOWNORMAL};

use crate::frame_panel::Framing;
use crate::gfx::{Gpu, Surface};
use crate::stroke::{primary, Stroke};
use crate::tiles::Tiles;
use crate::ui::{self, TextBox};
use crate::{ms, Config, Report, Reporter};
use crate::{place, win};

#[path = "view_canvas.rs"]
mod canvas_paint;

pub struct View {
    pub hwnd: HWND,
    pub base: Image,
    pub ed: Editor,
    pub fonts: Option<std::rc::Rc<Fonts>>,
    pub text: Option<TextBox>,
    /// A short status message ("Copied") and when it disappears.
    pub note: Option<(String, Instant)>,
    pub palette: Vec<Rgba>,
    pub keys: snaprkaps_settings::EditorShortcuts,
    pub framing: Framing,
    pub saver: Option<Saver>,
    pub saved: Option<crate::SavedHook>,
    problem: Option<crate::ProblemHook>,
    /// Zoom and pan of the canvas, and the canvas area in screen pixels (last frame's).
    pub zoom: Zoom,
    pub viewport: RectF,
    /// The button dragging the image, while panning.
    pub pan: Option<egui::PointerButton>,
    ctx: egui::Context,
    renderer: egui_directx11::Renderer,
    surface: Surface,
    canvas: Option<Tiles>,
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
        let hwnd = win::create("SnaprKaps", outer)?;
        place::dark_title(hwnd, crate::tokens::GROUND, crate::tokens::TEXT);
        let surface = match Surface::new(gpu, hwnd, win::client_size(hwnd)) {
            Ok(s) => s,
            Err(e) => {
                // SAFETY: `hwnd` was just created by `win::create` and is not owned by a `View` yet.
                let _ = unsafe { DestroyWindow(hwnd) };
                return Err(windows::core::Error::new(
                    windows::core::HRESULT(e.code().0),
                    e.message(),
                ));
            }
        };
        let renderer = match egui_directx11::Renderer::new(&gpu.device) {
            Ok(r) => r,
            Err(e) => {
                // SAFETY: `hwnd` was just created by `win::create` and is not owned by a `View` yet.
                let _ = unsafe { DestroyWindow(hwnd) };
                return Err(windows::core::Error::new(
                    windows::core::HRESULT(e.code().0),
                    e.message(),
                ));
            }
        };
        let ctx = egui::Context::default();
        crate::tokens::apply_a2(&ctx);
        // Ctrl+0, Ctrl+plus and Ctrl+minus zoom the canvas, not egui's interface.
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        ui::install_fonts(&ctx);
        let mut ed = Editor::new(base.width, base.height);
        if let Some(c) = config.palette.first() {
            ed.color = *c;
        }
        ed.width = config.width;
        let zoom = Zoom::new((base.width, base.height));
        Ok(Self {
            hwnd,
            base,
            ed,
            fonts,
            text: None,
            note: None,
            palette: config.palette.clone(),
            keys: config.keys.clone(),
            framing: Framing::new(&config.frame),
            saver: config.saver.clone(),
            saved: config.saved.clone(),
            problem: config.problem.clone(),
            zoom,
            viewport: RectF::default(),
            pan: None,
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

    /// Takes new shortcuts and repaints, so tooltips show them.
    pub fn set_keys(&mut self, keys: &snaprkaps_settings::EditorShortcuts) {
        self.keys = keys.clone();
        self.next_paint = Some(Instant::now());
    }

    /// Tells the user something went wrong without closing the window.
    pub fn warn(&self, message: String) {
        if let Some(problem) = &self.problem {
            problem(message);
        }
    }

    /// When this window next wants to paint, if it does.
    pub fn next_paint(&self) -> Option<Instant> {
        let news = win::with_inbox(self.hwnd, |ib| ib.dirty || ib.close);
        // Never later than the time the loop noted before asking, or it would not paint.
        news.then_some(self.start).or(self.next_paint)
    }

    /// The image as it would be exported now, framed if this window's frame is on.
    pub fn exported(&mut self) -> Image {
        let picture = export::export(&self.base, &self.ed.doc, self.fonts.as_deref());
        let (framed, warning) = self.framing.apply(picture);
        if let Some(message) = warning {
            self.warn(message);
        }
        framed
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
            if let Some(t) = snaprkaps_clipboard::read_text(self.hwnd) {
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
                let _ = snaprkaps_clipboard::copy_text(self.hwnd, t);
            }
        }
        let cursor = crate::cursor::cursor(platform.cursor_icon);
        win::with_inbox(self.hwnd, |ib| ib.cursor = cursor);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_editor_window_with_news_is_due_when_the_loop_looks() {
        let gpu = Gpu::new().expect("a Direct3D device");
        let (base, config) = (Image::filled(8, 8, [0; 4]), Config::default());
        let (outer, opened) = (place::centered(400.0, 300.0), (Instant::now(), false));
        let view = View::open(&gpu, base, None, &config, outer, opened).expect("window");
        win::with_inbox(view.hwnd, |ib| ib.dirty = true);
        let now = Instant::now(); // the loop notes the time first and asks after
        std::thread::sleep(Duration::from_millis(2));
        assert!(view.next_paint().is_some_and(|due| due <= now));
    }
}
