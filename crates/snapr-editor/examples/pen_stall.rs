//! Draws pen strokes in one editor window by posting mouse messages to it (the real mouse and
//! keyboard are not touched) and prints every stroke's frame timings. Each new stroke starts on
//! empty canvas, away from earlier strokes and the selection's handles (a press on a shape
//! grabs it). Then each stroke is grabbed and dragged, and those drags are timed too.
//! With `--real`, the strokes are real input instead (SendInput: press, a move every 1 ms,
//! release), which moves the mouse: don't touch it while it runs. Drags stay posted.
//! The 1920×1080 image is synthetic.
//! cargo run --release -p snapr-editor --example pen_stall [strokes] [--real]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use snapr_annotate::Image;
use snapr_editor::{Config, Editors, Report};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK, MOUSEINPUT, MOUSE_EVENT_FLAGS,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetClientRect, GetSystemMetrics, PostMessageW, SM_CXVIRTUALSCREEN,
    SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WM_CLOSE, WM_KEYDOWN, WM_KEYUP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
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

/// A real mouse event at screen point `p`.
fn send(p: (i32, i32), flags: MOUSE_EVENT_FLAGS) {
    // SAFETY: plain metric queries.
    let (vx, vy, vw, vh) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN).max(2),
            GetSystemMetrics(SM_CYVIRTUALSCREEN).max(2),
        )
    };
    let mi = MOUSEINPUT {
        dx: ((p.0 - vx) as i64 * 65535 / (vw - 1) as i64) as i32,
        dy: ((p.1 - vy) as i64 * 65535 / (vh - 1) as i64) as i32,
        dwFlags: flags | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK | MOUSEEVENTF_MOVE,
        ..Default::default()
    };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi },
    };
    // SAFETY: one fully initialised INPUT.
    unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
}

/// Like [`stroke`], but with real input at the same pace.
fn real_stroke(hwnd: HWND, from: (i32, i32), to: (i32, i32), steps: i32) {
    let screen = |p: (i32, i32)| {
        let mut pt = POINT { x: p.0, y: p.1 };
        // SAFETY: a live window and a valid in/out pointer.
        let _ = unsafe { ClientToScreen(hwnd, &mut pt) };
        (pt.x, pt.y)
    };
    let (from, to) = (screen(from), screen(to));
    send(from, MOUSE_EVENT_FLAGS(0));
    std::thread::sleep(Duration::from_millis(20));
    send(from, MOUSEEVENTF_LEFTDOWN);
    let start = Instant::now();
    for i in 1..=steps {
        let due = start + Duration::from_millis(i as u64);
        while Instant::now() < due {
            std::hint::spin_loop();
        }
        let x = from.0 + (to.0 - from.0) * i / steps;
        let y = from.1 + (to.1 - from.1) * i / steps;
        send((x, y), MOUSE_EVENT_FLAGS(0));
    }
    std::thread::sleep(Duration::from_millis(10));
    send(to, MOUSEEVENTF_LEFTUP);
}

fn main() {
    // SAFETY: plain process setting, before any window exists.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let real = std::env::args().any(|a| a == "--real");
    let strokes: usize = std::env::args()
        .skip(1)
        .find_map(|n| n.parse().ok())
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
        if real {
            real_stroke(hwnd, (left, y), (right, y), 500);
        } else {
            stroke(hwnd, (left, y), (right, y), 500);
        }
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
