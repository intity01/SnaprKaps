//! Continuous WGC frame source (Monitor/Region or Window) into a reusable BGRA staging buffer.

#[path = "source_d3d.rs"]
mod d3d;

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use snaprkaps_capture::Gpu;
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D11::{ID3D11Texture2D, D3D11_TEXTURE2D_DESC};
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindow};
use windows_core::Interface;

use crate::frame_store::{FrameStore, KEPT_FRAMES};
use crate::model::RecordTarget;
use crate::scale::fit_bgra_letterbox;
pub use d3d::qpc_now_100ns;
use d3d::{create_staging, open_capture_item, readback_box};

/// Capture buffers: the frames kept plus one free for Windows to draw into.
const POOL_BUFFERS: i32 = KEPT_FRAMES as i32 + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollStatus {
    NewFrame,
    Unchanged,
    TargetClosed,
}

pub struct CaptureSource {
    gpu: Gpu,
    pool: Direct3D11CaptureFramePool,
    pool_size: SizeInt32,
    session: GraphicsCaptureSession,
    arrived: Receiver<()>,
    /// Newest frames with their draw times, taken out of the pool as soon as they arrive. Frames
    /// left in the pool make Windows hold back newer ones, so a poll got a stale picture.
    frames: Arc<Mutex<FrameStore<Direct3D11CaptureFrame>>>,
    staging: ID3D11Texture2D,
    staging_w: u32,
    staging_h: u32,
    src_scratch: Vec<u8>,
    crop_x: u32,
    crop_y: u32,
    pub width: u32,
    pub height: u32,
    window_hwnd: Option<HWND>,
}

impl CaptureSource {
    pub fn open(target: RecordTarget) -> Result<Self, String> {
        let gpu = Gpu::new().map_err(|e| format!("GPU init failed: {e}"))?;
        let d3d::OpenedItem {
            item,
            crop_x,
            crop_y,
            width: w,
            height: h,
            window_hwnd,
        } = open_capture_item(target)?;

        let size = item.Size().map_err(|e| format!("Size: {e}"))?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &gpu.winrt,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            POOL_BUFFERS,
            size,
        )
        .map_err(|e| format!("FramePool: {e}"))?;
        let (frames, arrived) = d3d::collect_frames(&pool)?;

        let session = pool
            .CreateCaptureSession(&item)
            .map_err(|e| format!("CaptureSession: {e}"))?;
        let _ = session.SetIsCursorCaptureEnabled(true);
        let _ = session.SetIsBorderRequired(false);
        // Windows spaces capture frames at least ~16.7 ms apart by default, which on a 144 Hz
        // screen means every 3rd refresh (48 Hz) and uneven 30/60 fps video. Ask for every
        // refresh; older Windows without this setting keeps its default.
        let _ = session.SetMinUpdateInterval(windows::Foundation::TimeSpan { Duration: 10_000 });
        session
            .StartCapture()
            .map_err(|e| format!("StartCapture: {e}"))?;

        let staging = create_staging(&gpu, w, h)?;
        Ok(Self {
            gpu,
            pool,
            pool_size: size,
            session,
            arrived,
            frames,
            staging,
            staging_w: w,
            staging_h: h,
            src_scratch: Vec::new(),
            crop_x,
            crop_y,
            width: w,
            height: h,
            window_hwnd,
        })
    }

    pub fn wait_first_frame(
        &mut self,
        timeout: Duration,
        out_bgra: &mut [u8],
    ) -> Result<bool, String> {
        let deadline = Instant::now() + timeout;
        loop {
            match self.poll_latest(out_bgra)? {
                PollStatus::NewFrame => return Ok(true),
                PollStatus::TargetClosed => return Err("Target window was closed".into()),
                PollStatus::Unchanged => {
                    let left = deadline.saturating_duration_since(Instant::now());
                    if left.is_zero() || self.arrived.recv_timeout(left).is_err() {
                        return Ok(false);
                    }
                }
            }
        }
    }

    pub fn poll_latest(&mut self, out_bgra: &mut [u8]) -> Result<PollStatus, String> {
        self.poll_nearest(out_bgra, i64::MAX)
    }

    /// Copy the frame drawn closest to `target` (`qpc_now_100ns` clock) into `out_bgra`.
    pub fn poll_nearest(&mut self, out_bgra: &mut [u8], target: i64) -> Result<PollStatus, String> {
        if let Some(hwnd) = self.window_hwnd {
            // SAFETY: live window handle validity & minimized state check.
            unsafe {
                if !IsWindow(Some(hwnd)).as_bool() {
                    return Ok(PollStatus::TargetClosed);
                }
                if IsIconic(hwnd).as_bool() {
                    while self.arrived.try_recv().is_ok() {}
                    self.close_all();
                    return Ok(PollStatus::Unchanged);
                }
            }
        }
        while self.arrived.try_recv().is_ok() {}
        let (picked, older) = match self.frames.lock() {
            Ok(mut s) => s.take_nearest(target),
            Err(_) => (None, Vec::new()),
        };
        for old in older {
            let _ = old.Close();
        }
        let Some((frame, _)) = picked else {
            return Ok(PollStatus::Unchanged);
        };
        let content = frame
            .ContentSize()
            .map_err(|e| format!("ContentSize: {e}"))?;
        if content.Width <= 0 || content.Height <= 0 {
            let _ = frame.Close();
            return Ok(PollStatus::Unchanged);
        }
        let copy_res = self.copy_frame_to_buf(&frame, content, out_bgra);
        let _ = frame.Close();
        if self.window_hwnd.is_some()
            && (content.Width != self.pool_size.Width || content.Height != self.pool_size.Height)
        {
            let _ = self.pool.Recreate(
                &self.gpu.winrt,
                DirectXPixelFormat::B8G8R8A8UIntNormalized,
                POOL_BUFFERS,
                content,
            );
            self.pool_size = content;
        }
        copy_res?;
        Ok(PollStatus::NewFrame)
    }

    fn close_all(&self) {
        let all = self
            .frames
            .lock()
            .map(|mut s| s.drain_all())
            .unwrap_or_default();
        for frame in all {
            let _ = frame.Close();
        }
    }

    fn ensure_staging(&mut self, w: u32, h: u32) -> Result<(), String> {
        if self.staging_w != w || self.staging_h != h {
            self.staging = create_staging(&self.gpu, w, h)?;
            self.staging_w = w;
            self.staging_h = h;
        }
        Ok(())
    }

    fn copy_frame_to_buf(
        &mut self,
        frame: &Direct3D11CaptureFrame,
        content: SizeInt32,
        out_bgra: &mut [u8],
    ) -> Result<(), String> {
        let access: IDirect3DDxgiInterfaceAccess = frame
            .Surface()
            .and_then(|s| s.cast())
            .map_err(|e| format!("surface cast: {e}"))?;
        // SAFETY: surface belongs to `self.gpu.device`.
        let src_tex: ID3D11Texture2D =
            unsafe { access.GetInterface() }.map_err(|e| format!("GetInterface: {e}"))?;
        let mut held = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: querying live texture dimensions.
        unsafe { src_tex.GetDesc(&mut held) };

        if self.window_hwnd.is_some() {
            let valid_w = (content.Width.max(0) as u32).min(held.Width);
            let valid_h = (content.Height.max(0) as u32).min(held.Height);
            if valid_w == 0 || valid_h == 0 {
                return Ok(());
            }
            self.ensure_staging(valid_w, valid_h)?;
            if valid_w == self.width && valid_h == self.height {
                return readback_box(
                    &self.gpu,
                    &self.staging,
                    &src_tex,
                    0,
                    0,
                    valid_w,
                    valid_h,
                    self.width,
                    self.height,
                    out_bgra,
                );
            }
            let need = valid_w as usize * valid_h as usize * 4;
            if self.src_scratch.len() != need {
                self.src_scratch.resize(need, 0);
            }
            readback_box(
                &self.gpu,
                &self.staging,
                &src_tex,
                0,
                0,
                valid_w,
                valid_h,
                valid_w,
                valid_h,
                &mut self.src_scratch,
            )?;
            fit_bgra_letterbox(
                &self.src_scratch,
                valid_w,
                valid_h,
                out_bgra,
                self.width,
                self.height,
            );
            return Ok(());
        }

        let avail_w = held.Width.saturating_sub(self.crop_x);
        let avail_h = held.Height.saturating_sub(self.crop_y);
        let copy_w = self.width.min(avail_w);
        let copy_h = self.height.min(avail_h);
        readback_box(
            &self.gpu,
            &self.staging,
            &src_tex,
            self.crop_x,
            self.crop_y,
            copy_w,
            copy_h,
            self.width,
            self.height,
            out_bgra,
        )
    }
}

impl Drop for CaptureSource {
    fn drop(&mut self) {
        let _ = self.session.Close();
        self.close_all();
        let _ = self.pool.Close();
    }
}
