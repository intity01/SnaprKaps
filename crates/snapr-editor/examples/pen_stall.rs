//! Draws pen strokes in one editor window by posting mouse messages to it (the real mouse and
//! keyboard are not touched) and prints every stroke's frame timings. Each new stroke starts on
//! empty canvas, away from earlier strokes and the selection's handles (a press on a shape
//! grabs it). Then each stroke is grabbed and dragged, and those drags are timed too.
//! The 1920×1080 image is synthetic. cargo run --release -p snapr-editor --example pen_stall [strokes]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use snapr_annotate::Image;
use snapr_editor::{Config, Editors, Report};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClientRect, PostMessageW, WM_CLOSE, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE,
};

const MK_LBUTTON: usize = 1;

fn post(hwnd: HWND, msg: u32, wp: usize, x: i32, y: i32) {
    let lp = ((y as u32 & 0xFFFF) << 16 | (x as u32 & 0xFFFF)) as isize;
    // SAFETY: posting to our own editor window.
    let _ = unsafe { PostMessageW(Some(hwnd), msg, WPARAM(wp), LPARAM(lp)) };
}

fn stroke(hwnd: HWND, from: (i32, i32), to: (i32, i32), steps: i32) {
    post(hwnd, WM_MOUSEMOVE, 0, from.0, from.1);
    std::thread::sleep(Duration::from_millis(20));
    post(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, from.0, from.1);
    let start = Instant::now();
    for i in 1..=steps {
        let due = start + Duration::from_millis(i as u64);
        while Instant::now() < due {
            std::hint::spin_loop();
        }
        let x = from.0 + (to.0 - from.0) * i / steps;
        let y = from.1 + (to.1 - from.1) * i / steps;
        post(hwnd, WM_MOUSEMOVE, MK_LBUTTON, x, y);
    }
    post(hwnd, WM_LBUTTONUP, 0, to.0, to.1);
}

fn main() {
    // SAFETY: plain process setting, before any window exists.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let strokes: usize = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(20);
    let (w, h) = (1920u32, 1080u32);
    let data: Vec<u8> = (0..w * h)
        .flat_map(|i| [(i % 251) as u8, (i % 241) as u8, (i % 239) as u8, 255])
        .collect();
    let image = Image::from_bgra(w, h, data).expect("image");
    let (tx, rx) = channel();
    let tx = Mutex::new(tx);
    let config = Config {
        report: Some(Arc::new(move |r| {
            let _ = tx.lock().map(|t| t.send(r));
        })),
        ..Default::default()
    };
    let editors = Editors::start(config).expect("starting the editor thread");
    std::thread::sleep(Duration::from_secs(1));
    editors.open(image, Instant::now());
    let wait = |want: fn(&Report) -> bool| loop {
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(r) if want(&r) => return Some(r),
            Ok(_) => continue,
            Err(_) => return None,
        }
    };
    if wait(|r| matches!(r, Report::FirstFrame { .. })).is_none() {
        return eprintln!("no first frame");
    }
    std::thread::sleep(Duration::from_millis(300));
    // SAFETY: our own window, found by its class.
    let Ok(hwnd) = (unsafe { FindWindowW(w!("snapr-editor"), None) }) else {
        return eprintln!("no editor window");
    };
    let mut c = RECT::default();
    // SAFETY: a live window and a valid out pointer.
    let _ = unsafe { GetClientRect(hwnd, &mut c) };
    let (cx, cy) = (c.right / 2, c.bottom / 2);
    post(hwnd, WM_KEYDOWN, 0x50, 0, 0); // P: pen
    post(hwnd, WM_KEYUP, 0x50, 0, 0);
    std::thread::sleep(Duration::from_millis(100));
    // Flat strokes on rows far enough apart that a press never lands on an earlier one.
    let rows = strokes.max(1) as i32;
    let gap = (c.bottom * 8 / 10 / rows).max(12);
    let top = cy - gap * (rows - 1) / 2;
    let (left, right) = (cx - 300, cx + 300);
    let report = |what: &str, i: usize| match wait(|r| matches!(r, Report::Stroke { .. })) {
        Some(Report::Stroke {
            frames,
            max_frame_ms,
            max_present_ms,
            max_gap_ms,
        }) => {
            println!(
                "{what} {:2}: frames {frames:3}, max work {max_frame_ms:5.2} ms, max present {max_present_ms:5.2} ms, max gap {max_gap_ms:5.2} ms",
                i + 1
            );
            true
        }
        _ => {
            eprintln!("no {what} report {}", i + 1);
            false
        }
    };
    for i in 0..strokes {
        let y = top + gap * i as i32;
        stroke(hwnd, (left, y), (right, y), 500);
        if !report("stroke", i) {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // Grab each stroke in its middle and drag it a little to the right.
    for i in 0..strokes {
        let y = top + gap * i as i32;
        stroke(hwnd, (cx, y), (cx + 40, y), 500);
        if !report("drag  ", i) {
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    post(hwnd, WM_CLOSE, 0, 0, 0);
    std::thread::sleep(Duration::from_millis(300));
}
