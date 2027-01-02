//! Opens the editor on a screenshot of the primary monitor (taken with GDI, only for this
//! demo). cargo run --release -p snaprkaps-editor --example demo

use snaprkaps_annotate::Image;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

fn grab() -> Option<Image> {
    // SAFETY: standard GDI screen copy into a DIB section we own; every handle is released.
    unsafe {
        let (w, h) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let screen = GetDC(None);
        let mem = CreateCompatibleDC(Some(screen));
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp.into());
        BitBlt(mem, 0, 0, w, h, Some(screen), 0, 0, SRCCOPY).ok()?;
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut data = vec![0u8; (w * h * 4) as usize];
        GetDIBits(
            mem,
            bmp,
            0,
            h as u32,
            Some(data.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        SelectObject(mem, old);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        ReleaseDC(None, screen);
        data.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        Image::from_bgra(w as u32, h as u32, data)
    }
}

fn main() {
    // SAFETY: plain process setting, before any window exists.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let image = grab().expect("screen grab");
    let editors =
        snaprkaps_editor::Editors::start(Default::default()).expect("starting the editor thread");
    let windows = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(1);
    for _ in 0..windows {
        editors.open(
            image.clone(),
            snaprkaps_annotate::Cut::Rect,
            std::time::Instant::now(),
        );
    }
    while editors.open_windows() > 0 {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
}
