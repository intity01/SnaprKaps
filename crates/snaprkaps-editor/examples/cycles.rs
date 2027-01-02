//! Opens and closes the editor 20 times on a 1920×1080 image and prints each first-frame time
//! and the process memory after every close. Sends no mouse or keyboard input: windows are
//! closed with WM_CLOSE. cargo run --release -p snaprkaps-editor --example cycles [rounds]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use snaprkaps_annotate::Image;
use snaprkaps_editor::{Config, Editors, Report};
use windows::core::w;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::GetCurrentProcess;
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};

fn memory_mb() -> (f64, f64) {
    let mut pmc = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    // SAFETY: our own process handle and a correctly sized struct.
    let _ = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb) };
    const MB: f64 = 1024.0 * 1024.0;
    (
        pmc.WorkingSetSize as f64 / MB,
        pmc.PagefileUsage as f64 / MB,
    )
}

fn main() {
    // SAFETY: plain process setting, before any window exists.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let rounds: usize = std::env::args()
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
    // Let the editor thread create its Direct3D device and fonts first, so round 1 measures
    // opening a window only. In SnaprKaps the thread starts on the first toast click, so its
    // cold first frame also includes the device (~17 ms, see docs/ARCHITECTURE.md).
    std::thread::sleep(Duration::from_secs(2));
    let (ws0, pv0) = memory_mb();
    println!("before: working set {ws0:.1} MB, private {pv0:.1} MB");
    for i in 0..rounds {
        editors.open(image.clone(), snaprkaps_annotate::Cut::Rect, Instant::now());
        let first = loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Report::FirstFrame { ms, .. }) => break ms,
                Ok(_) => continue,
                Err(_) => return eprintln!("no first frame in round {}", i + 1),
            }
        };
        std::thread::sleep(Duration::from_millis(200));
        // SAFETY: finds and closes our own editor window by its class.
        unsafe {
            let hwnd = FindWindowW(w!("snaprkaps-editor"), None).expect("editor window");
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        loop {
            match rx.recv_timeout(Duration::from_secs(5)) {
                Ok(Report::AllClosed) => break,
                Ok(_) => continue,
                Err(_) => return eprintln!("window did not close in round {}", i + 1),
            }
        }
        std::thread::sleep(Duration::from_millis(300));
        let (ws, pv) = memory_mb();
        println!(
            "round {:2}: first frame {first:6.1} ms, after close working set {ws:6.1} MB, private {pv:6.1} MB",
            i + 1
        );
    }
}
