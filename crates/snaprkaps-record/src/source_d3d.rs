//! D3D11 staging texture allocation, WGC item creation, and cropped CPU readback helpers.

use snaprkaps_capture::Gpu;
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};

use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem,
};
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Texture2D, D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindow};

use crate::frame_store::FrameStore;
use crate::model::{even_dimensions, RecordTarget};

pub(super) struct OpenedItem {
    pub item: GraphicsCaptureItem,
    pub crop_x: u32,
    pub crop_y: u32,
    pub width: u32,
    pub height: u32,
    pub window_hwnd: Option<HWND>,
}

pub(super) fn open_capture_item(target: RecordTarget) -> Result<OpenedItem, String> {
    let interop = windows_core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
        .map_err(|e| format!("WGC interop: {e}"))?;

    match target {
        RecordTarget::Region {
            rect,
            monitor_rect,
            hmonitor,
        } => {
            let hm = HMONITOR(hmonitor as *mut core::ffi::c_void);
            // SAFETY: caller enumerated this monitor handle.
            let item: GraphicsCaptureItem = unsafe { interop.CreateForMonitor(hm) }
                .map_err(|e| format!("CreateForMonitor: {e}"))?;
            let mon_sz = item.Size().map_err(|e| format!("item.Size: {e}"))?;
            let cx = (rect.left - monitor_rect.left).max(0) as u32;
            let cy = (rect.top - monitor_rect.top).max(0) as u32;
            let max_w = (mon_sz.Width.max(0) as u32).saturating_sub(cx);
            let max_h = (mon_sz.Height.max(0) as u32).saturating_sub(cy);
            let req_w = (rect.width().max(0) as u32).min(max_w);
            let req_h = (rect.height().max(0) as u32).min(max_h);
            let (ew, eh) = even_dimensions(req_w, req_h)
                .ok_or_else(|| "Selected region is smaller than 16x16".to_string())?;
            Ok(OpenedItem {
                item,
                crop_x: cx,
                crop_y: cy,
                width: ew,
                height: eh,
                window_hwnd: None,
            })
        }
        RecordTarget::Window { hwnd: raw } => {
            let hwnd = HWND(raw as *mut core::ffi::c_void);
            // SAFETY: validating live target window before opening WGC session.
            unsafe {
                if !IsWindow(Some(hwnd)).as_bool() {
                    return Err("Target window was closed".into());
                }
                if IsIconic(hwnd).as_bool() {
                    return Err("Target window is minimized".into());
                }
            }
            // SAFETY: verified HWND validity above.
            let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(hwnd) }
                .map_err(|e| format!("CreateForWindow: {e}"))?;
            let sz = item.Size().map_err(|e| format!("window Size: {e}"))?;
            let (ew, eh) = even_dimensions(sz.Width.max(0) as u32, sz.Height.max(0) as u32)
                .ok_or_else(|| "Target window is smaller than 16x16".to_string())?;
            Ok(OpenedItem {
                item,
                crop_x: 0,
                crop_y: 0,
                width: ew,
                height: eh,
                window_hwnd: Some(hwnd),
            })
        }
    }
}

/// The size of the textures a window is captured into: as large as its screen. After a window
/// grows, Windows sends one picture cut to the old texture and then nothing until the window
/// changes again, so there has to be room for it from the start.
pub(super) fn room_to_grow(hwnd: HWND, now: SizeInt32) -> SizeInt32 {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a live out-parameter with its size filled in; a window that is gone only
    // gets the nearest screen.
    let known =
        unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) };
    if !known.as_bool() {
        return now;
    }
    let screen = info.rcMonitor;
    SizeInt32 {
        Width: now.Width.max(screen.right - screen.left),
        Height: now.Height.max(screen.bottom - screen.top),
    }
}

pub(super) fn create_staging(
    gpu: &Gpu,
    width: u32,
    height: u32,
) -> Result<ID3D11Texture2D, String> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: width.max(1),
        Height: height.max(1),
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: D3D11_USAGE_STAGING,
        BindFlags: 0,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
        MiscFlags: 0,
    };
    let mut tex = None;
    // SAFETY: valid D3D11 staging texture descriptor on live device.
    unsafe { gpu.device.CreateTexture2D(&desc, None, Some(&mut tex)) }
        .map_err(|e| format!("CreateTexture2D staging: {e}"))?;
    tex.ok_or_else(|| "CreateTexture2D staging returned null".into())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn readback_box(
    gpu: &Gpu,
    staging: &ID3D11Texture2D,
    src_tex: &ID3D11Texture2D,
    crop_x: u32,
    crop_y: u32,
    copy_w: u32,
    copy_h: u32,
    dst_w: u32,
    dst_h: u32,
    out_bgra: &mut [u8],
) -> Result<(), String> {
    if copy_w == 0 || copy_h == 0 {
        return Ok(());
    }
    let bx = D3D11_BOX {
        left: crop_x,
        top: crop_y,
        front: 0,
        right: crop_x + copy_w,
        bottom: crop_y + copy_h,
        back: 1,
    };
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    // SAFETY: copying exact subresource box into our staging texture and mapping CPU readback.
    unsafe {
        gpu.context
            .CopySubresourceRegion(staging, 0, 0, 0, 0, src_tex, 0, Some(&bx));
        gpu.context
            .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
            .map_err(|e| format!("Map staging: {e}"))?;
        let src_pitch = mapped.RowPitch as usize;
        let dst_pitch = dst_w as usize * 4;
        if copy_w < dst_w || copy_h < dst_h {
            out_bgra.fill(0);
        }
        for row in 0..copy_h as usize {
            let s = (mapped.pData as *const u8).add(row * src_pitch);
            let d = out_bgra.as_mut_ptr().add(row * dst_pitch);
            std::ptr::copy_nonoverlapping(s, d, copy_w as usize * 4);
        }
        gpu.context.Unmap(staging, 0);
    }
    Ok(())
}

/// Now, on the clock capture frames are stamped with (`SystemRelativeTime`, 100 ns units).
pub fn qpc_now_100ns() -> i64 {
    use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
    let (mut count, mut freq) = (0i64, 0i64);
    // SAFETY: two live out-parameters; both calls cannot fail on Windows XP or later.
    let ok = unsafe {
        QueryPerformanceCounter(&mut count).is_ok() && QueryPerformanceFrequency(&mut freq).is_ok()
    };
    if !ok || freq <= 0 {
        return 0;
    }
    ((i128::from(count) * 10_000_000) / i128::from(freq)) as i64
}

type SharedFrames = Arc<Mutex<FrameStore<Direct3D11CaptureFrame>>>;

/// Take every frame out of `pool` as it arrives and keep the newest few with their draw times.
/// The receiver gets a signal per arrival (for waiting on the first frame).
pub(super) fn collect_frames(
    pool: &Direct3D11CaptureFramePool,
) -> Result<(SharedFrames, Receiver<()>), String> {
    let (tx, arrived) = channel::<()>();
    let frames: SharedFrames = Arc::new(Mutex::new(FrameStore::default()));
    let store = Arc::clone(&frames);
    pool.FrameArrived(&TypedEventHandler::new(
        move |pool: windows_core::Ref<Direct3D11CaptureFramePool>, _| {
            if let Some(p) = pool.as_ref() {
                while let Ok(frame) = p.TryGetNextFrame() {
                    let drawn = frame.SystemRelativeTime().map(|t| t.Duration).unwrap_or(0);
                    let extra = match store.lock() {
                        Ok(mut s) => s.push(frame, drawn),
                        Err(_) => Some(frame),
                    };
                    if let Some(old) = extra {
                        let _ = old.Close();
                    }
                }
            }
            let _ = tx.send(());
            Ok(())
        },
    ))
    .map_err(|e| format!("FrameArrived: {e}"))?;
    Ok((frames, arrived))
}

/// The larger of `a` and `b` on each side.
pub(super) fn larger(a: SizeInt32, b: SizeInt32) -> SizeInt32 {
    SizeInt32 {
        Width: a.Width.max(b.Width),
        Height: a.Height.max(b.Height),
    }
}
