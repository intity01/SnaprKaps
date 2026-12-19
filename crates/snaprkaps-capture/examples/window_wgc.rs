//! Spike for SNAPR-003: capturing one window (not the screen) with Windows.Graphics.Capture.
//!
//! For each top-level app window, including minimised ones, it times the first frame, reports
//! its size and how much of it is black, and whether the yellow border could be turned off.
//! Reads only: moves no mouse, presses no keys, restores or moves no window, saves no image.
//! Prints the program name and window class, never the title.
//!
//! `cargo run --release -p snaprkaps-capture --example window_wgc -- 3` captures each window 3 times.

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use snaprkaps_capture::Gpu;
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem};
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Texture2D, D3D11_CPU_ACCESS_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{Interface, BOOL, PWSTR};

struct Target {
    hwnd: HWND,
    program: String,
    class: String,
    minimised: bool,
    rect: RECT,
}

extern "system" fn collect(hwnd: HWND, lp: LPARAM) -> BOOL {
    // SAFETY: `lp` is the &mut Vec<HWND> passed to EnumWindows below.
    let out = unsafe { &mut *(lp.0 as *mut Vec<HWND>) };
    out.push(hwnd);
    true.into()
}

fn text(f: impl FnOnce(&mut [u16]) -> i32) -> String {
    let mut buf = [0u16; 260];
    let n = f(&mut buf).max(0) as usize;
    String::from_utf16_lossy(&buf[..n.min(buf.len())])
}

fn program(hwnd: HWND) -> String {
    let mut pid = 0;
    // SAFETY: read-only process queries; the handle is closed below.
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return "?".into();
        };
        let mut buf = [0u16; 520];
        let mut len = buf.len() as u32;
        let ok =
            QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        if ok.is_err() {
            return "?".into();
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        path.rsplit('\\').next().unwrap_or("?").to_string()
    }
}

/// App windows a user would pick: visible (or minimised), titled, unowned, not tool windows,
/// not cloaked (other virtual desktops, suspended UWP).
fn targets() -> Vec<Target> {
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: the callback only pushes into `all`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(collect), LPARAM(&mut all as *mut _ as isize)) };
    let me = std::process::id();
    let mut out = Vec::new();
    for hwnd in all {
        // SAFETY: read-only window queries on handles from EnumWindows.
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, &mut cloaked as *mut _ as *mut _, 4);
            let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid());
            if pid == me
                || !IsWindowVisible(hwnd).as_bool()
                || GetWindowTextLengthW(hwnd) == 0
                || ex & WS_EX_TOOLWINDOW.0 != 0
                || cloaked != 0
                || owned
            {
                continue;
            }
            let class = text(|b| GetClassNameW(hwnd, b));
            if class == "Progman" || class == "Shell_TrayWnd" {
                continue;
            }
            let mut rect = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rect);
            out.push(Target {
                hwnd,
                program: program(hwnd),
                class,
                minimised: IsIconic(hwnd).as_bool(),
                rect,
            });
        }
    }
    out
}

struct Shot {
    item_ms: f64,
    first_frame_ms: Option<f64>,
    size: (i32, i32),
    black_pct: f64,
    border_off: bool,
}

fn capture(
    gpu: &Gpu,
    interop: &IGraphicsCaptureItemInterop,
    hwnd: HWND,
) -> windows_core::Result<Shot> {
    let t0 = Instant::now();
    // SAFETY: `hwnd` is a live top-level window from EnumWindows.
    let item: GraphicsCaptureItem = unsafe { interop.CreateForWindow(hwnd)? };
    let item_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
        &gpu.winrt,
        DirectXPixelFormat::B8G8R8A8UIntNormalized,
        1,
        item.Size()?,
    )?;
    let (tx, rx) = channel();
    pool.FrameArrived(&TypedEventHandler::new(move |_, _| {
        let _ = tx.send(Instant::now());
        Ok(())
    }))?;
    let session = pool.CreateCaptureSession(&item)?;
    let _ = session.SetIsCursorCaptureEnabled(false);
    let border_off = session.SetIsBorderRequired(false).is_ok();
    session.StartCapture()?;
    let mut shot = Shot {
        item_ms,
        first_frame_ms: None,
        size: (0, 0),
        black_pct: 0.0,
        border_off,
    };
    if let Ok(t) = rx.recv_timeout(Duration::from_millis(1500)) {
        shot.first_frame_ms = Some((t - t0).as_secs_f64() * 1000.0);
        let frame = pool.TryGetNextFrame()?;
        let size = frame.ContentSize()?;
        shot.size = (size.Width, size.Height);
        let access: IDirect3DDxgiInterfaceAccess = frame.Surface()?.cast()?;
        // SAFETY: the capture surface is a D3D11 texture on our device.
        let tex: ID3D11Texture2D = unsafe { access.GetInterface()? };
        shot.black_pct = black_percent(gpu, &tex, size.Width, size.Height)?;
        frame.Close()?;
    }
    let _ = session.Close();
    let _ = pool.Close();
    Ok(shot)
}

/// Share of pixels inside the content area whose R, G and B are all below 8.
fn black_percent(gpu: &Gpu, tex: &ID3D11Texture2D, w: i32, h: i32) -> windows_core::Result<f64> {
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    // SAFETY: plain query and a staging copy on our own device; the map is released below.
    unsafe {
        tex.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.BindFlags = 0;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        desc.MiscFlags = 0;
        let mut staging = None;
        gpu.device
            .CreateTexture2D(&desc, None, Some(&mut staging))?;
        let staging = staging.ok_or_else(windows_core::Error::empty)?;
        gpu.context.CopyResource(&staging, tex);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        gpu.context
            .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
        let (w, h) = (
            (w.max(0) as u32).min(desc.Width),
            (h.max(0) as u32).min(desc.Height),
        );
        let mut black = 0u64;
        for y in 0..h {
            let row = std::slice::from_raw_parts(
                (m.pData as *const u8).add((y * m.RowPitch) as usize),
                (w * 4) as usize,
            );
            black += row
                .chunks_exact(4)
                .filter(|p| p[0] < 8 && p[1] < 8 && p[2] < 8)
                .count() as u64;
        }
        gpu.context.Unmap(&staging, 0);
        let total = (w as u64 * h as u64).max(1);
        Ok(black as f64 * 100.0 / total as f64)
    }
}

fn main() -> windows_core::Result<()> {
    snaprkaps_capture::monitors::enable_per_monitor_dpi();
    let gpu = Gpu::new()?;
    let interop = windows_core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
    let rounds: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(1);
    println!("program\tclass\tminimised\twindow_wxh\titem_ms\tfirst_frame_ms\tframe_wxh\tblack_pct\tborder_off");
    let list = targets();
    for (t, _) in list
        .iter()
        .take(20)
        .flat_map(|t| (0..rounds).map(move |i| (t, i)))
    {
        let (ww, wh) = (t.rect.right - t.rect.left, t.rect.bottom - t.rect.top);
        let r = capture(&gpu, &interop, t.hwnd);
        match r {
            Ok(s) => println!(
                "{}\t{}\t{}\t{}x{}\t{:.1}\t{}\t{}x{}\t{:.1}\t{}",
                t.program,
                t.class,
                t.minimised,
                ww,
                wh,
                s.item_ms,
                s.first_frame_ms
                    .map_or("none in 1.5 s".into(), |v| format!("{v:.1}")),
                s.size.0,
                s.size.1,
                s.black_pct,
                s.border_off
            ),
            Err(e) => println!(
                "{}\t{}\t{}\t{}x{}\terror: {e}",
                t.program, t.class, t.minimised, ww, wh
            ),
        }
    }
    Ok(())
}
