//! Swap chain, DirectComposition, and Direct2D frame-paint helpers for `Renderer`.

use snaprkaps_capture::Gpu;
use snaprkaps_core::{Cut, Rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectComposition::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows_core::{Interface, Result};

use crate::bar_look::BarLook;
use crate::labels::Labels;
use crate::sel_anim::RectF;
use crate::viewfinder::{draw_viewfinder, radii, rounded, ViewfinderBrushes};

pub const DIM_MAX_ALPHA: f32 = 0.55;
pub const CLEAR: D2D1_COLOR_F = D2D1_COLOR_F {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0.0,
};

pub struct LastSelection {
    pub rect: RectF,
    pub exact: Rect,
    pub dragging: bool,
    pub label: String,
    pub dpi: u32,
    pub whole_screen: bool,
    pub cut: Cut,
}

pub struct Pipeline {
    pub dcomp: IDCompositionDevice,
    pub target_comp: IDCompositionTarget,
    pub visual: IDCompositionVisual,
    pub swapchain: IDXGISwapChain1,
    pub dc: ID2D1DeviceContext,
    pub dim: ID2D1SolidColorBrush,
    pub vf: ViewfinderBrushes,
    pub labels: Labels,
    pub look: BarLook,
}

pub fn rect_f(r: Rect) -> D2D_RECT_F {
    D2D_RECT_F {
        left: r.left as f32,
        top: r.top as f32,
        right: r.right as f32,
        bottom: r.bottom as f32,
    }
}

pub fn bitmap_props(
    alpha: D2D1_ALPHA_MODE,
    options: D2D1_BITMAP_OPTIONS,
) -> D2D1_BITMAP_PROPERTIES1 {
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

pub fn create_pipeline(gpu: &Gpu, hwnd: HWND, width: u32, height: u32) -> Result<Pipeline> {
    // SAFETY: COM object creation on live devices; descriptors stay alive for each call.
    unsafe {
        let dcomp: IDCompositionDevice = DCompositionCreateDevice(&gpu.dxgi)?;
        let target_comp = dcomp.CreateTargetForHwnd(hwnd, true)?;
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
        target_comp.SetRoot(&visual)?;
        dcomp.Commit()?;

        let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dc = d2d
            .CreateDevice(&gpu.dxgi)?
            .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
        let back: IDXGISurface = swapchain.GetBuffer(0)?;
        let target_props = bitmap_props(
            D2D1_ALPHA_MODE_PREMULTIPLIED,
            D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        );
        let target_bmp = dc.CreateBitmapFromDxgiSurface(&back, Some(&target_props))?;
        dc.SetTarget(&target_bmp);
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        dc.SetDpi(96.0, 96.0);
        let dim_col = D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: DIM_MAX_ALPHA,
        };
        let dim = dc.CreateSolidColorBrush(&dim_col, None)?;
        let vf = ViewfinderBrushes::new(&dc)?;
        let labels = Labels::new()?;
        let look = BarLook::new(&dc)?;
        Ok(Pipeline {
            dcomp,
            target_comp,
            visual,
            swapchain,
            dc,
            dim,
            vf,
            labels,
            look,
        })
    }
}

/// Dims the whole screen but the shape the selection is cut to.
///
/// # Safety
/// Caller holds an open `BeginDraw` / `EndDraw` block on `dc`.
unsafe fn dim_around(
    dc: &ID2D1DeviceContext,
    dim: &ID2D1SolidColorBrush,
    full: Rect,
    s: &LastSelection,
) -> Result<()> {
    let r = s.rect;
    let hole = D2D_RECT_F {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    };
    // SAFETY: geometry from the context's own factory, drawn inside the caller's block.
    unsafe {
        let factory = dc.GetFactory()?;
        let all = factory.CreateRectangleGeometry(&rect_f(full))?;
        let radius = radii(s.cut, r.width(), r.height());
        let hole = factory.CreateRoundedRectangleGeometry(&rounded(hole, radius))?;
        let parts = [Some(all.cast()?), Some(hole.cast()?)];
        let around = factory.CreateGeometryGroup(D2D1_FILL_MODE_ALTERNATE, &parts)?;
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        dc.FillGeometry(&around, dim, None);
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
    }
    Ok(())
}

/// Fills dim bands around `hole` and draws the viewfinder when a selection is active.
///
/// # Safety
/// Caller holds an open `BeginDraw` / `EndDraw` block on `dc` and valid resources.
pub unsafe fn paint_dim_and_viewfinder(
    dc: &ID2D1DeviceContext,
    dim: &ID2D1SolidColorBrush,
    labels: &mut Labels,
    vf: &ViewfinderBrushes,
    full: Rect,
    alpha: f32,
    sel: Option<&LastSelection>,
) {
    let screen = RectF::from_rect(full);
    // SAFETY: live Direct2D draw calls inside caller's BeginDraw block.
    unsafe {
        dim.SetOpacity(alpha);
        match sel {
            None => dc.FillRectangle(&rect_f(full), dim),
            Some(s) if s.whole_screen => {
                dc.FillRectangle(&rect_f(full), dim);
                draw_viewfinder(dc, labels, vf, s, screen, alpha);
            }
            Some(s) if s.cut != Cut::Rect && dim_around(dc, dim, full, s).is_ok() => {
                draw_viewfinder(dc, labels, vf, s, screen, alpha);
            }
            Some(s) => {
                let hole = Rect::new(
                    s.rect.left.round() as i32,
                    s.rect.top.round() as i32,
                    s.rect.right.round() as i32,
                    s.rect.bottom.round() as i32,
                );
                for band in [
                    Rect::new(full.left, full.top, full.right, hole.top),
                    Rect::new(full.left, hole.bottom, full.right, full.bottom),
                    Rect::new(full.left, hole.top, hole.left, hole.bottom),
                    Rect::new(hole.right, hole.top, full.right, hole.bottom),
                ] {
                    if !band.is_empty() {
                        dc.FillRectangle(&rect_f(band), dim);
                    }
                }
                draw_viewfinder(dc, labels, vf, s, screen, alpha);
            }
        }
        dim.SetOpacity(1.0);
    }
}
