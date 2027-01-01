//! Opens one editor window on a synthetic image and waits until it is closed, for trying the
//! editor without capturing. cargo run --release -p snaprkaps-editor --example open [width height]

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use snaprkaps_annotate::Image;
use snaprkaps_editor::{Config, Editors, Report};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

fn main() {
    // SAFETY: plain process setting, before any window exists.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let arg = |i: usize, d: u32| {
        std::env::args()
            .nth(i)
            .and_then(|a| a.parse().ok())
            .unwrap_or(d)
    };
    let (w, h) = (arg(1, 800).max(1), arg(2, 500).max(1));
    // A checker of 8-px squares over a colour gradient, so sharpness and position are easy to see.
    let data: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let (x, y) = (i % w, i / w);
            let check = if (x / 8 + y / 8) % 2 == 0 { 40 } else { 0 };
            [
                (x * 255 / w) as u8,
                (y * 255 / h) as u8,
                (120 + check) as u8,
                255,
            ]
        })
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
    editors.open(image, snaprkaps_annotate::Cut::Rect, Instant::now());
    while let Ok(r) = rx.recv() {
        if r == Report::AllClosed {
            break;
        }
    }
}
