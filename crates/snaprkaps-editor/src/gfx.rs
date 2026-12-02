//! The Direct3D 11 device the editor thread draws with, and each window's swap chain.

use windows::Win32::Foundation::HWND;
use windows61::core::{Interface, Result};
use windows61::Win32::Foundation::HMODULE;
use windows61::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows61::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11RenderTargetView, ID3D11Texture2D,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_RENDER_TARGET_VIEW_DESC, D3D11_RTV_DIMENSION_TEXTURE2D,
    D3D11_SDK_VERSION,
};
use windows61::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_SAMPLE_DESC,
};
use windows61::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIFactory2, IDXGISwapChain1, DXGI_PRESENT, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};

pub struct Gpu {
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
}

impl Gpu {
    pub fn new() -> Result<Self> {
        let mut device = None;
        let mut context = None;
        // SAFETY: plain creation call; out pointers are valid for the call.
        unsafe {
            D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?
        };
        Ok(Self {
            device: device.expect("D3D11CreateDevice succeeded, so it set the device"),
            context: context.expect("D3D11CreateDevice succeeded, so it set the context"),
        })
    }
}

/// A blt-model swap chain for one window, with its render target view.
///
/// Not flip model: during a real mouse drag, DWM kept moving a flip-model editor window
/// between composition and independent flip / overlay planes, and Present blocked for 2-5
/// refreshes at each switch (SNAPR-004 R10, tasks/SNAPR-004.log.md). A blt-model window is
/// always composed, at the cost of one copy per frame.
pub struct Surface {
    swap: IDXGISwapChain1,
    rtv: Option<ID3D11RenderTargetView>,
    pub size: (u32, u32),
}

impl Surface {
    pub fn new(gpu: &Gpu, hwnd: HWND, size: (u32, u32)) -> Result<Self> {
        let size = (size.0.max(1), size.1.max(1));
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: size.0,
            Height: size.1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 1,
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            ..Default::default()
        };
        let hwnd = windows61::Win32::Foundation::HWND(hwnd.0);
        // SAFETY: the device is live and `hwnd` is a window of this thread.
        let swap = unsafe {
            let dxgi: IDXGIDevice = gpu.device.cast()?;
            let factory: IDXGIFactory2 = dxgi.GetAdapter()?.GetParent()?;
            factory.CreateSwapChainForHwnd(&gpu.device, hwnd, &desc, None, None)?
        };
        Ok(Self {
            swap,
            rtv: None,
            size,
        })
    }

    /// The back buffer's render target, created on first use after a resize.
    pub fn target(&mut self, gpu: &Gpu) -> Result<ID3D11RenderTargetView> {
        if let Some(rtv) = &self.rtv {
            return Ok(rtv.clone());
        }
        let mut rtv = None;
        // SAFETY: buffer 0 of a live swap chain; the out pointer is valid for the call.
        unsafe {
            let back: ID3D11Texture2D = self.swap.GetBuffer(0)?;
            // egui-directx11 outputs linear colour; an sRGB view encodes it back on write.
            // (Flip-model swap chains cannot be sRGB themselves, but their views can.)
            let desc = D3D11_RENDER_TARGET_VIEW_DESC {
                Format: DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
                ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D,
                ..Default::default()
            };
            gpu.device
                .CreateRenderTargetView(&back, Some(&desc), Some(&mut rtv))?;
        }
        let rtv = rtv.expect("CreateRenderTargetView succeeded, so it set the view");
        self.rtv = Some(rtv.clone());
        Ok(rtv)
    }

    pub fn resize(&mut self, size: (u32, u32)) -> Result<()> {
        let size = (size.0.max(1), size.1.max(1));
        if size == self.size {
            return Ok(());
        }
        // All views of the back buffers must be released before ResizeBuffers.
        self.rtv = None;
        // SAFETY: no outstanding back-buffer references remain (dropped above).
        unsafe {
            self.swap.ResizeBuffers(
                0,
                size.0,
                size.1,
                Default::default(),
                DXGI_SWAP_CHAIN_FLAG(0),
            )?
        };
        self.size = size;
        Ok(())
    }

    /// Shows the frame, waiting for the next vertical blank.
    pub fn present(&self) -> Result<()> {
        // SAFETY: live swap chain.
        unsafe { self.swap.Present(1, DXGI_PRESENT(0)).ok() }
    }
}
