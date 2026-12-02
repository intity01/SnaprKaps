//! Grabbing every monitor at once into one canvas texture.

use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

use snaprkaps_core::{Desktop, Point};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11RenderTargetView, ID3D11Texture2D, D3D11_BIND_RENDER_TARGET, D3D11_BIND_SHADER_RESOURCE,
    D3D11_BOX, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows_core::{Interface, Result};

use crate::gpu::Gpu;
use crate::monitors::MonitorHandle;

/// The frozen desktop: one BGRA texture the size of the virtual screen. Canvas pixel (0,0) is
/// the virtual-screen origin; areas no monitor covers are black.
#[derive(Clone)]
pub struct Canvas {
    pub texture: ID3D11Texture2D,
    pub width: u32,
    pub height: u32,
}

struct Source {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    place: Point,
    done: bool,
}

/// A capture in flight. All monitors are captured in parallel.
///
/// `notify` runs on a system thread each time a monitor's frame arrives; use it to wake the UI
/// thread (for example by posting a window message), which then calls [`CaptureJob::poll`].
/// Use [`CaptureJob::finish`] to block when the frames are needed right away.
pub struct CaptureJob {
    gpu: Gpu,
    canvas: Canvas,
    sources: Vec<Source>,
    arrived: Receiver<usize>,
}

impl CaptureJob {
    pub fn start(
        gpu: &Gpu,
        desktop: &Desktop,
        monitors: &[MonitorHandle],
        notify: impl Fn() + Send + Clone + 'static,
    ) -> Result<Self> {
        let canvas = make_canvas(gpu, desktop)?;
        let interop = windows_core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let (tx, arrived) = channel();
        let origin = desktop.origin();
        // Built first so that, if a later monitor fails to start, `Drop` closes the sessions
        // already running.
        let mut job = Self {
            gpu: gpu.clone(),
            canvas,
            sources: Vec::with_capacity(monitors.len()),
            arrived,
        };
        for (i, m) in monitors.iter().enumerate() {
            // SAFETY: `m.handle` came from EnumDisplayMonitors moments ago.
            let item: GraphicsCaptureItem = unsafe { interop.CreateForMonitor(m.handle)? };
            let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
                &gpu.winrt,
                DirectXPixelFormat::B8G8R8A8UIntNormalized,
                1,
                item.Size()?,
            )?;
            let (tx, notify) = (tx.clone(), notify.clone());
            pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
                let _ = tx.send(i);
                notify();
                Ok(())
            }))?;
            let session = pool.CreateCaptureSession(&item)?;
            let _ = session.SetIsCursorCaptureEnabled(false);
            let _ = session.SetIsBorderRequired(false);
            session.StartCapture()?;
            let place = Point::new(m.info.rect.left - origin.x, m.info.rect.top - origin.y);
            job.sources.push(Source {
                pool,
                session,
                place,
                done: false,
            });
        }
        Ok(job)
    }

    /// Copies every frame that has arrived into the canvas without waiting. Returns the canvas
    /// once all monitors are in.
    pub fn poll(&mut self) -> Result<Option<Canvas>> {
        while let Ok(i) = self.arrived.try_recv() {
            self.take_frame(i)?;
        }
        Ok(self
            .sources
            .iter()
            .all(|s| s.done)
            .then(|| self.canvas.clone()))
    }

    /// Waits for every monitor's first frame and copies each into the canvas.
    pub fn finish(mut self, timeout: Duration) -> Result<Canvas> {
        let deadline = Instant::now() + timeout;
        while self.sources.iter().any(|s| !s.done) {
            let left = deadline.saturating_duration_since(Instant::now());
            let Ok(i) = self.arrived.recv_timeout(left) else {
                return Err(windows_core::Error::new(
                    windows::Win32::Foundation::E_FAIL,
                    "screen capture timed out",
                ));
            };
            self.take_frame(i)?;
        }
        Ok(self.canvas.clone())
    }

    fn take_frame(&mut self, i: usize) -> Result<()> {
        let src = &mut self.sources[i];
        if src.done {
            return Ok(());
        }
        // A notification without a frame is not expected; fail loudly instead of waiting forever.
        let frame = src.pool.TryGetNextFrame()?;
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        // SAFETY: the capture surface is a D3D11 texture on our device.
        let tex: ID3D11Texture2D = unsafe { access.GetInterface()? };
        let size = frame.ContentSize()?;
        let w = (size.Width.max(0) as u32).min(self.canvas.width - src.place.x as u32);
        let h = (size.Height.max(0) as u32).min(self.canvas.height - src.place.y as u32);
        let bx = D3D11_BOX {
            left: 0,
            top: 0,
            front: 0,
            right: w,
            bottom: h,
            back: 1,
        };
        // SAFETY: both textures live on `self.gpu.device`, and the box lies inside both.
        unsafe {
            self.gpu.context.CopySubresourceRegion(
                &self.canvas.texture,
                0,
                src.place.x as u32,
                src.place.y as u32,
                0,
                &tex,
                0,
                Some(&bx),
            );
        }
        frame.Close()?;
        src.done = true;
        Ok(())
    }
}

impl Drop for CaptureJob {
    fn drop(&mut self) {
        for s in &self.sources {
            let _ = s.session.Close();
            let _ = s.pool.Close();
        }
    }
}

fn make_canvas(gpu: &Gpu, desktop: &Desktop) -> Result<Canvas> {
    let b = desktop.bounds();
    let (width, height) = (b.width().max(1) as u32, b.height().max(1) as u32);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
        CPUAccessFlags: 0,
        MiscFlags: 0,
    };
    let mut texture = None;
    // SAFETY: `desc` is fully initialised and the out-pointer is a live local.
    unsafe {
        gpu.device
            .CreateTexture2D(&desc, None, Some(&mut texture))?
    };
    let texture: ID3D11Texture2D = texture.ok_or_else(windows_core::Error::empty)?;
    // Always cleared: holes between monitors, and any part of a monitor whose frame comes back
    // smaller than the monitor, must be black rather than leftover GPU memory.
    clear_black(gpu, &texture)?;
    Ok(Canvas {
        texture,
        width,
        height,
    })
}

/// Fills the canvas with opaque black.
fn clear_black(gpu: &Gpu, texture: &ID3D11Texture2D) -> Result<()> {
    let mut rtv: Option<ID3D11RenderTargetView> = None;
    // SAFETY: the texture has RENDER_TARGET binding; out-pointer is a live local.
    unsafe {
        gpu.device
            .CreateRenderTargetView(texture, None, Some(&mut rtv))?;
        if let Some(rtv) = rtv {
            gpu.context
                .ClearRenderTargetView(&rtv, &[0.0, 0.0, 0.0, 1.0]);
        }
    }
    Ok(())
}
