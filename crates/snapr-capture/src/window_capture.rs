//! Per-window Windows.Graphics.Capture for capturing occluded desktop app windows (`R7`).

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem};
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Texture2D, D3D11_BIND_SHADER_RESOURCE, D3D11_BOX, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindow};
use windows_core::Interface;

use crate::gpu::Gpu;
use crate::job::Canvas;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowCaptureError {
    Closed,
    Minimized,
    Timeout,
    Os(String),
}

impl WindowCaptureError {
    pub fn title(&self, thai: bool) -> &'static str {
        if thai {
            "จับภาพแอปไม่สำเร็จ"
        } else {
            "Could not capture window"
        }
    }

    pub fn message(&self, thai: bool) -> String {
        match (self, thai) {
            (Self::Closed, true) => "หน้าต่างนี้ถูกปิดไปแล้ว".into(),
            (Self::Closed, false) => "That window was closed before capture.".into(),
            (Self::Minimized, true) => "หน้าต่างถูกย่ออยู่ กรุณาเปิดขึ้นมาก่อน".into(),
            (Self::Minimized, false) => "Window is minimized; restore it before capturing.".into(),
            (Self::Timeout, true) => "ไม่ได้รับภาพจากหน้าต่างภายใน 1 วินาที".into(),
            (Self::Timeout, false) => "Window did not produce a frame within 1 s.".into(),
            (Self::Os(msg), _) => msg.clone(),
        }
    }
}

pub fn capture_window(
    gpu: &Gpu,
    hwnd_raw: isize,
    timeout: Duration,
) -> Result<Canvas, WindowCaptureError> {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    // SAFETY: plain validity checks on target HWND.
    unsafe {
        if !IsWindow(Some(hwnd)).as_bool() {
            return Err(WindowCaptureError::Closed);
        }
        if IsIconic(hwnd).as_bool() {
            return Err(WindowCaptureError::Minimized);
        }
    }

    let interop = windows_core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
        .map_err(|e| WindowCaptureError::Os(e.message()))?;
    // SAFETY: checked HWND validity immediately above; CreateForWindow validates cleanly.
    let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(hwnd) }
        .map_err(|e| WindowCaptureError::Os(e.message()))?;
    let size = item
        .Size()
        .map_err(|e| WindowCaptureError::Os(e.message()))?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
        &gpu.winrt,
        DirectXPixelFormat::B8G8R8A8UIntNormalized,
        1,
        size,
    )
    .map_err(|e| WindowCaptureError::Os(e.message()))?;

    let (tx, rx) = channel::<()>();
    pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
        let _ = tx.send(());
        Ok(())
    }))
    .map_err(|e| WindowCaptureError::Os(e.message()))?;

    let session = pool
        .CreateCaptureSession(&item)
        .map_err(|e| WindowCaptureError::Os(e.message()))?;
    let _ = session.SetIsCursorCaptureEnabled(false);
    let _ = session.SetIsBorderRequired(false);
    session
        .StartCapture()
        .map_err(|e| WindowCaptureError::Os(e.message()))?;

    let res = wait_and_copy(gpu, &pool, &rx, timeout);
    let _ = session.Close();
    let _ = pool.Close();
    res
}

fn wait_and_copy(
    gpu: &Gpu,
    pool: &Direct3D11CaptureFramePool,
    rx: &std::sync::mpsc::Receiver<()>,
    timeout: Duration,
) -> Result<Canvas, WindowCaptureError> {
    let deadline = Instant::now() + timeout;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() || rx.recv_timeout(left).is_err() {
            return Err(WindowCaptureError::Timeout);
        }
        let Ok(frame) = pool.TryGetNextFrame() else {
            continue;
        };
        let sz = frame
            .ContentSize()
            .map_err(|e| WindowCaptureError::Os(e.message()))?;
        let (w, h) = (sz.Width.max(0) as u32, sz.Height.max(0) as u32);
        if w == 0 || h == 0 {
            let _ = frame.Close();
            continue;
        }
        let access: IDirect3DDxgiInterfaceAccess = frame
            .Surface()
            .and_then(|s| s.cast())
            .map_err(|e| WindowCaptureError::Os(e.message()))?;
        // SAFETY: capture surface texture belongs to `gpu.device`.
        let src_tex: ID3D11Texture2D =
            unsafe { access.GetInterface() }.map_err(|e| WindowCaptureError::Os(e.message()))?;

        // A window that grew since the pool was made reports more content than the surface
        // holds; a box past its edge would copy nothing.
        let mut held = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: writes the description of the live texture.
        unsafe { src_tex.GetDesc(&mut held) };
        let (w, h) = (w.min(held.Width), h.min(held.Height));

        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut dst = None;
        // SAFETY: creating D3D11 texture of matching format & size and copying exact box.
        unsafe {
            gpu.device
                .CreateTexture2D(&desc, None, Some(&mut dst))
                .map_err(|e| WindowCaptureError::Os(e.message()))?;
            let dst = dst.ok_or_else(|| WindowCaptureError::Os("CreateTexture2D null".into()))?;
            let bx = D3D11_BOX {
                left: 0,
                top: 0,
                front: 0,
                right: w,
                bottom: h,
                back: 1,
            };
            gpu.context
                .CopySubresourceRegion(&dst, 0, 0, 0, 0, &src_tex, 0, Some(&bx));
            let _ = frame.Close();
            return Ok(Canvas {
                texture: dst,
                width: w,
                height: h,
            });
        }
    }
}
