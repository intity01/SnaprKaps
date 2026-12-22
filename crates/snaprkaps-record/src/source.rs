//! Continuous WGC frame source (Monitor/Region or Window) into a reusable BGRA staging buffer.

#[path = "source_copy.rs"]
mod copy;
#[path = "source_d3d.rs"]
mod d3d;
#[path = "source_window.rs"]
mod window;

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
use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindow};

use crate::frame_store::{FrameStore, KEPT_FRAMES};
use crate::model::RecordTarget;
use crate::nv12_gpu::Nv12Gpu;
pub use d3d::qpc_now_100ns;
use d3d::{create_staging, larger, open_capture_item};
use window::{PointerState, SizeGate};

/// Capture buffers: the frames kept plus one free for Windows to draw into.
const POOL_BUFFERS: i32 = KEPT_FRAMES as i32 + 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollStatus {
    NewFrame,
    Unchanged,
    TargetClosed,
}

/// Where the newest picture is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    /// In the buffer given to the last poll.
    Buffer,
    /// Only on the graphics card.
    Card,
    /// On the card, and fetched into the buffer too.
    Both,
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
    /// Set once the pictures may stay on the graphics card.
    convert: Option<Nv12Gpu>,
    held: Held,
    crop_x: u32,
    crop_y: u32,
    pub width: u32,
    pub height: u32,
    window_hwnd: Option<HWND>,
    /// A window's picture before the pointer is drawn over it.
    clean: Vec<u8>,
    /// The size of the window in the picture shown last.
    shown_content: (u32, u32),
    size_gate: SizeGate,
    /// The newest picture of a new size, not shown yet.
    kept_back: Option<Direct3D11CaptureFrame>,
    pointer: PointerState,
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
        let size = window_hwnd.map_or(size, |hwnd| d3d::room_to_grow(hwnd, size));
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
        // A window's pointer is drawn here instead, see source_window.rs.
        let _ = session.SetIsCursorCaptureEnabled(window_hwnd.is_none());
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
            convert: None,
            held: Held::Buffer,
            crop_x,
            crop_y,
            width: w,
            height: h,
            window_hwnd,
            clean: Vec::new(),
            shown_content: (w, h),
            size_gate: SizeGate::default(),
            kept_back: None,
            pointer: PointerState::default(),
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

    /// Copy the frame drawn closest to `target` (`qpc_now_100ns` clock) into `out_bgra`, or keep it
    /// on the card after [`Self::convert_on_card`].
    pub fn poll_nearest(&mut self, out_bgra: &mut [u8], target: i64) -> Result<PollStatus, String> {
        if let Some(hwnd) = self.window_hwnd {
            // SAFETY: live window handle validity & minimized state check.
            unsafe {
                if !IsWindow(Some(hwnd)).as_bool() {
                    return Ok(PollStatus::TargetClosed);
                }
                if IsIconic(hwnd).as_bool() {
                    while self.arrived.try_recv().is_ok() {}
                    self.drop_kept_back();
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
        let mut fresh = false;
        if let Some((frame, at)) = picked {
            fresh = self.take(frame, at, out_bgra)?;
        }
        if self.window_hwnd.is_none() {
            return Ok(if fresh {
                PollStatus::NewFrame
            } else {
                PollStatus::Unchanged
            });
        }
        if self.size_gate.idle(qpc_now_100ns()) {
            fresh |= self.show_kept_back(out_bgra)?;
        }
        // Before the first picture there is nothing to draw the pointer over; while a new size
        // settles, the old picture stays.
        if !fresh && (self.size_gate.waiting() || !self.size_gate.started()) {
            return Ok(PollStatus::Unchanged);
        }
        if !self.pointer_moved() && !fresh {
            return Ok(PollStatus::Unchanged);
        }
        self.show_pointer(out_bgra);
        Ok(PollStatus::NewFrame)
    }

    /// Copies `frame`, drawn at `at`, and closes it; one of a new size is kept back instead, so the
    /// picture shown stays whole. `true` = there is a new picture to show.
    fn take(
        &mut self,
        frame: Direct3D11CaptureFrame,
        at: i64,
        out_bgra: &mut [u8],
    ) -> Result<bool, String> {
        let content = frame
            .ContentSize()
            .map_err(|e| format!("ContentSize: {e}"))?;
        if content.Width <= 0 || content.Height <= 0 {
            let _ = frame.Close();
            return Ok(false);
        }
        self.drop_kept_back();
        let show = self.window_hwnd.is_none()
            || self.size_gate.arrived((content.Width, content.Height), at);
        let copy_res = if show {
            let copied = self.copy_frame_to_buf(&frame, content, out_bgra);
            let _ = frame.Close();
            copied
        } else {
            self.kept_back = Some(frame);
            Ok(())
        };
        // Only a window that moved to a larger screen gets here. Neither side may shrink, and the
        // new screen leaves room to grow as the first one did.
        let outgrown =
            content.Width > self.pool_size.Width || content.Height > self.pool_size.Height;
        if let Some(hwnd) = self.window_hwnd.filter(|_| outgrown) {
            let size = d3d::room_to_grow(hwnd, larger(self.pool_size, content));
            let made = self.pool.Recreate(
                &self.gpu.winrt,
                DirectXPixelFormat::B8G8R8A8UIntNormalized,
                POOL_BUFFERS,
                size,
            );
            // After a failure the next frame that does not fit tries again.
            if made.is_ok() {
                self.pool_size = size;
            }
        }
        copy_res?;
        Ok(show)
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
}

impl Drop for CaptureSource {
    fn drop(&mut self) {
        let _ = self.session.Close();
        self.drop_kept_back();
        self.close_all();
        let _ = self.pool.Close();
    }
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "source_live_tests.rs"]
mod live_tests;
