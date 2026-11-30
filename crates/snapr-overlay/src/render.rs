//! Direct2D drawing into a DirectComposition swap chain with premultiplied alpha, so the
//! overlay can be partly transparent over the live desktop.

use snapr_capture::icons::AppIcon;
use snapr_capture::{Canvas, Gpu};
use snapr_core::bar::BarLayout;
use snapr_core::{Desktop, Rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows_core::{Interface, Result};

use crate::bar_cache::BarCache;
use crate::bar_layer::{BarLayer, BarView};
use crate::bar_res::BarResources;

const DIM: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.45,
};
const EDGE: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 1.0,
    g: 1.0,
    b: 1.0,
    a: 1.0,
};
const CLEAR: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

pub struct Renderer {
    device: windows::Win32::Graphics::Direct3D11::ID3D11Device,
    width: u32,
    height: u32,
    _dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    _visual: IDCompositionVisual,
    swapchain: IDXGISwapChain1,
    dc: ID2D1DeviceContext,
    target: ID2D1Bitmap1,
    dim: ID2D1SolidColorBrush,
    edge: ID2D1SolidColorBrush,
    canvas: Option<ID2D1Bitmap1>,
    bar_res: BarResources,
    bar_cache: BarCache,
    /// Fade state of the bar on screen; `None` while no bar is shown.
    bar_layer: Option<BarLayer>,
    bar_shown: bool,
}

fn props(alpha: D2D1_ALPHA_MODE, options: D2D1_BITMAP_OPTIONS) -> D2D1_BITMAP_PROPERTIES1 {
    D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: alpha,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: options,
        colorContext: std::mem::ManuallyDrop::new(None),
    }
}

fn rect_f(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.left as f32,
        top: r.top as f32,
        right: r.right as f32,
        bottom: r.bottom as f32,
    }
}

impl Renderer {
    pub fn new(gpu: &Gpu, hwnd: HWND, width: u32, height: u32) -> Result<Self> {
        // SAFETY: COM object creation on live devices; every descriptor is fully initialised
        // and outlives the call that reads it.
        unsafe {
            let dcomp: IDCompositionDevice = DCompositionCreateDevice(&gpu.dxgi)?;
            let target = dcomp.CreateTargetForHwnd(hwnd, true)?;
            let visual = dcomp.CreateVisual()?;
            let factory: IDXGIFactory2 = gpu.dxgi.GetAdapter()?.GetParent()?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width,
                Height: height,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
                ..Default::default()
            };
            let swapchain = factory.CreateSwapChainForComposition(&gpu.device, &desc, None)?;
            visual.SetContent(&swapchain)?;
            target.SetRoot(&visual)?;
            dcomp.Commit()?;

            let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dc = d2d
                .CreateDevice(&gpu.dxgi)?
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let back: IDXGISurface = swapchain.GetBuffer(0)?;
            let target_props = props(
                D2D1_ALPHA_MODE_PREMULTIPLIED,
                D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            );
            let swap_target = dc.CreateBitmapFromDxgiSurface(&back, Some(&target_props))?;
            dc.SetTarget(&swap_target);
            dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
            // One Direct2D unit = one physical pixel, whatever the monitor scaling.
            dc.SetDpi(96.0, 96.0);
            let dim = dc.CreateSolidColorBrush(&DIM, None)?;
            let edge = dc.CreateSolidColorBrush(&EDGE, None)?;
            let bar_res = BarResources::new(&dc)?;
            Ok(Self {
                device: gpu.device.clone(),
                width,
                height,
                _dcomp: dcomp,
                _target: target,
                _visual: visual,
                swapchain,
                dc,
                target: swap_target,
                dim,
                edge,
                canvas: None,
                bar_res,
                bar_cache: BarCache::default(),
                bar_layer: None,
                bar_shown: false,
            })
        }
    }

    /// True if this renderer can be reused for a desktop of this size on this GPU.
    pub fn fits(&self, gpu: &Gpu, width: i32, height: i32) -> bool {
        self.device == gpu.device && self.width == width as u32 && self.height == height as u32
    }

    pub fn set_canvas(&mut self, canvas: &Canvas) -> Result<()> {
        let surface: IDXGISurface = canvas.texture.cast()?;
        let p = props(D2D1_ALPHA_MODE_IGNORE, D2D1_BITMAP_OPTIONS_NONE);
        // SAFETY: the canvas texture lives on the same device as the Direct2D context.
        self.canvas = Some(unsafe { self.dc.CreateBitmapFromDxgiSurface(&surface, Some(&p))? });
        Ok(())
    }

    pub fn set_icons(&mut self, icons: &[AppIcon]) {
        self.bar_res.set_icons(&self.dc, icons);
    }

    pub fn warm_bar(&mut self, layout: &BarLayout, dpi: u32) -> Result<()> {
        self.bar_cache
            .warm_up(&self.dc, &self.target, &mut self.bar_res, layout, dpi)
    }

    pub fn has_icon(&self, exe_name: &str) -> bool {
        self.bar_res.has_icon(exe_name)
    }

    /// Whether another frame is needed to finish a fade.
    pub fn animating(&self, bar: Option<&BarView<'_>>) -> bool {
        let now = std::time::Instant::now();
        match (&self.bar_layer, bar) {
            (Some(layer), Some(view)) => layer.running(view, now),
            _ => false,
        }
    }

    pub fn clear_canvas(&mut self) {
        self.canvas = None;
        self.bar_layer = None;
        let _ = self.paint(|_| {});
    }

    /// Frozen desktop (if captured yet), dimmed everywhere except the selection, plus Mode Bar.
    /// Whether the last presented frame showed the bar.
    pub fn drew_bar(&self) -> bool {
        self.bar_shown
    }

    pub fn draw(
        &mut self,
        desktop: &Desktop,
        selection: Option<Rect>,
        bar: Option<&BarView<'_>>,
    ) -> Result<f64> {
        let origin = desktop.origin();
        let full = Rect::from_size(0, 0, self.width as i32, self.height as i32);
        let sel = selection
            .and_then(|s| s.intersect(&desktop.bounds()))
            .map(|s| s.relative_to(origin));
        let edge_px = selection
            .and_then(|s| desktop.nearest_monitor(s.top_left()))
            .map_or(1, |m| m.px(1.0));
        let start = std::time::Instant::now();
        match bar {
            Some(view) => {
                let (bitmap, surface) = self.bar_cache.ensure_cached(
                    &self.dc,
                    &self.target,
                    &mut self.bar_res,
                    view.dpi,
                    view.layout,
                    view.hover,
                )?;
                BarLayer::advance(&mut self.bar_layer, view, &bitmap, surface, start);
            }
            None => self.bar_layer = None,
        }
        let canvas = self.canvas.clone();
        let (dim, edge, dc) = (self.dim.clone(), self.edge.clone(), self.dc.clone());
        // SAFETY: a single-threaded draw on our own context and swap chain.
        unsafe {
            dc.BeginDraw();
            dc.Clear(Some(&CLEAR));
            if let Some(bmp) = &canvas {
                dc.DrawBitmap(
                    bmp,
                    None,
                    1.0,
                    D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                    None,
                    None,
                );
            }
            match sel {
                None => dc.FillRectangle(&rect_f(full), &dim),
                Some(s) => {
                    for band in [
                        Rect::new(full.left, full.top, full.right, s.top),
                        Rect::new(full.left, s.bottom, full.right, full.bottom),
                        Rect::new(full.left, s.top, s.left, s.bottom),
                        Rect::new(s.right, s.top, full.right, s.bottom),
                    ] {
                        if !band.is_empty() {
                            dc.FillRectangle(&rect_f(band), &dim);
                        }
                    }
                    let e = edge_px as f32;
                    let r = rect_f(s);
                    let outline = D2D_RECT_F {
                        left: r.left - e / 2.0,
                        top: r.top - e / 2.0,
                        right: r.right + e / 2.0,
                        bottom: r.bottom + e / 2.0,
                    };
                    dc.DrawRectangle(&outline, &edge, e, None);
                }
            }
            let mut bar_shown = false;
            if let (Some(layer), Some(view)) = (&self.bar_layer, bar) {
                let screen = desktop.bounds();
                bar_shown = layer.draw(&dc, &mut self.bar_res, view, origin, start, screen);
            }
            dc.EndDraw(None, None)?;
            let work = start.elapsed().as_secs_f64() * 1000.0;
            self.swapchain.Present(1, DXGI_PRESENT(0)).ok()?;
            self.bar_shown = bar_shown;
            Ok(work)
        }
    }

    /// Draws one frame and presents it. Returns the drawing work in milliseconds, not counting
    /// the wait for vertical blank inside `Present`, so it can be compared with the refresh
    /// interval to tell whether snapr itself could drop a frame.
    fn paint(&mut self, body: impl FnOnce(&ID2D1DeviceContext)) -> Result<f64> {
        let start = std::time::Instant::now();
        // SAFETY: a single-threaded draw on our own context and swap chain.
        unsafe {
            self.dc.BeginDraw();
            self.dc.Clear(Some(&CLEAR));
            body(&self.dc);
            self.dc.EndDraw(None, None)?;
            let work = start.elapsed().as_secs_f64() * 1000.0;
            self.swapchain.Present(1, DXGI_PRESENT(0)).ok()?;
            Ok(work)
        }
    }
}
