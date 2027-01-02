//! Direct2D drawing into a DirectComposition swap chain with premultiplied alpha.

use std::time::Instant;

use snaprkaps_capture::icons::AppIcon;
use snaprkaps_capture::{Canvas, Gpu};
use snaprkaps_core::bar::BarLayout;
use snaprkaps_core::{Desktop, Point, Rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::D2D1_ALPHA_MODE_IGNORE;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::*;
use windows_core::{Interface, Result};

use crate::bar_layer::{BarLayer, BarView};
use crate::bar_look::BarLook;
use crate::labels::Labels;
use crate::render_init::{
    bitmap_props, create_pipeline, paint_dim_and_viewfinder, LastSelection, CLEAR,
};
use crate::sel_anim::{ease_out, RectTween, CLOSE_DUR};
use crate::viewfinder::{SelectionView, ViewfinderBrushes};

pub struct Renderer {
    device: windows::Win32::Graphics::Direct3D11::ID3D11Device,
    width: u32,
    height: u32,
    _dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    _visual: IDCompositionVisual,
    swapchain: IDXGISwapChain1,
    dc: ID2D1DeviceContext,
    dim: ID2D1SolidColorBrush,
    vf: ViewfinderBrushes,
    canvas: Option<ID2D1Bitmap1>,
    labels: Labels,
    look: BarLook,
    bar_layer: Option<BarLayer>,
    /// Glass is off: the bar keeps its solid fill.
    solid: bool,
    bar_shown: bool,
    last_origin: Point,
    sel_tween: RectTween,
    close_since: Option<Instant>,
    last_sel: Option<LastSelection>,
}

impl Renderer {
    pub fn new(gpu: &Gpu, hwnd: HWND, width: u32, height: u32) -> Result<Self> {
        let p = create_pipeline(gpu, hwnd, width, height)?;
        Ok(Self {
            device: gpu.device.clone(),
            width,
            height,
            _dcomp: p.dcomp,
            _target: p.target_comp,
            _visual: p.visual,
            swapchain: p.swapchain,
            dc: p.dc,
            dim: p.dim,
            vf: p.vf,
            canvas: None,
            labels: p.labels,
            look: p.look,
            bar_layer: None,
            solid: false,
            bar_shown: false,
            last_origin: Point::new(0, 0),
            sel_tween: RectTween::default(),
            close_since: None,
            last_sel: None,
        })
    }

    pub fn fits(&self, gpu: &Gpu, width: i32, height: i32) -> bool {
        self.device == gpu.device && self.width == width as u32 && self.height == height as u32
    }

    /// The dim starts at full strength: a fade-in would change the screen twice in a row
    /// (dim ramp, then the switch to the frozen capture), which reads as a flicker.
    pub fn begin_open(&mut self) {
        self.close_since = None;
        self.sel_tween.reset();
        self.last_sel = None;
    }

    pub fn begin_fade_out(&mut self) -> Result<()> {
        let now = Instant::now();
        self.close_since = Some(now);
        self.paint_fade_out(now)
    }

    /// Steps an active Esc fade-out; returns `true` when it has reached `0.0`.
    pub fn step_fade_out(&mut self) -> Result<bool> {
        let Some(since) = self.close_since else {
            return Ok(true);
        };
        let now = Instant::now();
        let done = ease_out(since, CLOSE_DUR, now, true) >= 1.0;
        self.paint_fade_out(now)?;
        if done {
            self.close_since = None;
        }
        Ok(done)
    }

    fn paint_fade_out(&mut self, now: Instant) -> Result<()> {
        let t = self
            .close_since
            .map_or(1.0, |s| ease_out(s, CLOSE_DUR, now, true));
        let alpha = (1.0 - t).clamp(0.0, 1.0);
        let _ = self.render_frame(alpha, now, None)?;
        Ok(())
    }

    fn render_frame(
        &mut self,
        alpha: f32,
        now: Instant,
        bar: Option<&BarView<'_>>,
    ) -> Result<(bool, f64)> {
        let full = Rect::from_size(0, 0, self.width as i32, self.height as i32);
        // SAFETY: single-threaded draw on our own Direct2D context and swap chain.
        unsafe {
            self.dc.BeginDraw();
            self.dc.Clear(Some(&CLEAR));
            if let Some(bmp) = &self.canvas {
                self.dc.DrawBitmap(
                    bmp,
                    None,
                    1.0,
                    D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    None,
                    None,
                );
            }
            paint_dim_and_viewfinder(
                &self.dc,
                &self.dim,
                &mut self.labels,
                &self.vf,
                full,
                alpha,
                self.last_sel.as_ref(),
            );
            let mut bar_shown = false;
            if let Some(layer) = &self.bar_layer {
                let hover = bar.and_then(|v| v.hover);
                let at = self.last_origin;
                bar_shown = layer.draw(&self.dc, &self.look, hover, at, now, (full, alpha));
            }
            self.dc.EndDraw(None, None)?;
            let work = now.elapsed().as_secs_f64() * 1000.0;
            self.swapchain.Present(1, DXGI_PRESENT(0)).ok()?;
            Ok((bar_shown, work))
        }
    }

    pub fn set_canvas(&mut self, canvas: &Canvas) -> Result<()> {
        let surface: IDXGISurface = canvas.texture.cast()?;
        let p = bitmap_props(D2D1_ALPHA_MODE_IGNORE, D2D1_BITMAP_OPTIONS_NONE);
        self.look.forget_picture();
        // SAFETY: the canvas texture lives on the same device as the Direct2D context.
        self.canvas = Some(unsafe { self.dc.CreateBitmapFromDxgiSurface(&surface, Some(&p))? });
        Ok(())
    }

    pub fn set_icons(&mut self, icons: &[AppIcon]) {
        self.look.set_icons(&self.dc, icons);
    }

    /// Draws the bar once where nobody sees it, so its shadow, fonts and shapes are ready.
    pub fn warm_bar(&mut self, layout: &BarLayout) -> Result<()> {
        let origin = layout.screen.top_left();
        self.look.prepare(&self.dc, None, layout, origin)?;
        let view = BarView {
            layout,
            hover: None,
            dim_idle: false,
            animate: false,
            pressed: false,
        };
        let now = Instant::now();
        let layer = BarLayer::new(&view, true, now);
        let full = Rect::from_size(0, 0, self.width as i32, self.height as i32);
        // SAFETY: one paired drawing block; the next frame clears the target before showing it.
        unsafe {
            self.dc.BeginDraw();
            layer.draw(&self.dc, &self.look, None, origin, now, (full, 1.0));
            self.dc.EndDraw(None, None)
        }
    }

    pub fn set_solid(&mut self, solid: bool) {
        self.solid = solid;
    }

    pub fn has_icon(&self, exe_name: &str) -> bool {
        self.look.has_icon(exe_name)
    }

    pub fn animating(&self, animate: bool) -> bool {
        let now = Instant::now();
        if self.close_since.is_some() || self.sel_tween.running(now, animate) {
            return true;
        }
        self.bar_layer.as_ref().is_some_and(|l| l.running(now))
    }

    pub fn clear_canvas(&mut self) {
        self.canvas = None;
        self.look.forget_picture();
        self.bar_layer = None;
        self.sel_tween.reset();
        self.close_since = None;
        self.last_sel = None;
        // SAFETY: clearing swap chain to transparent empty frame.
        unsafe {
            self.dc.BeginDraw();
            self.dc.Clear(Some(&CLEAR));
            let _ = self.dc.EndDraw(None, None);
            let _ = self.swapchain.Present(1, DXGI_PRESENT(0));
        }
    }

    /// Frames handed to the screen but not shown yet; `None` when Windows gives no statistics.
    pub fn queued(&self) -> Option<u32> {
        let mut fs = DXGI_FRAME_STATISTICS::default();
        // SAFETY: plain queries on the live swap chain.
        unsafe {
            let last = self.swapchain.GetLastPresentCount().ok()?;
            self.swapchain.GetFrameStatistics(&mut fs).ok()?;
            Some(last.saturating_sub(fs.PresentCount))
        }
    }

    pub fn drew_bar(&self) -> bool {
        self.bar_shown
    }

    pub fn draw(
        &mut self,
        desktop: &Desktop,
        selection: Option<SelectionView<'_>>,
        bar: Option<&BarView<'_>>,
        animate: bool,
    ) -> Result<f64> {
        let origin = desktop.origin();
        self.last_origin = origin;
        let exact_sel = selection.and_then(|s| {
            s.rect
                .intersect(&desktop.bounds())
                .map(|r| (r.relative_to(origin), s))
        });
        let now = Instant::now();
        let morphed = self.sel_tween.update(
            exact_sel.map(|(r, _)| r),
            selection.is_some_and(|s| s.dragging),
            now,
            animate,
        );
        if let Some(view) = bar {
            // Without its picture the glass closes: the bar must never be unreadable.
            let picture = self.canvas.as_ref().filter(|_| !self.solid);
            self.look.prepare(&self.dc, picture, view.layout, origin)?;
            let solid = picture.is_none();
            match &mut self.bar_layer {
                Some(layer) => layer.advance(view, solid, now),
                none => *none = Some(BarLayer::new(view, solid, now)),
            }
        } else {
            self.bar_layer = None;
        }
        let dpi = selection
            .and_then(|s| desktop.nearest_monitor(s.rect.top_left()))
            .map_or(96, |m| m.dpi);
        self.last_sel = morphed
            .zip(exact_sel)
            .map(|(rf, (exact, sv))| LastSelection {
                rect: rf,
                exact,
                dragging: sv.dragging,
                label: sv.label.unwrap_or_default().to_string(),
                dpi,
                whole_screen: sv.whole_screen,
                cut: sv.cut,
            });

        let (bar_shown, work) = self.render_frame(1.0, now, bar)?;
        self.bar_shown = bar_shown;
        Ok(work)
    }
}
