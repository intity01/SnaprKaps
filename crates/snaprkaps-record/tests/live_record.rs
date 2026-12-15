//! Live integration test: WGC monitor capture + InkBoard annotations -> playable MP4 & GIF.

#![cfg(windows)]

use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use snaprkaps_capture::monitors;
use snaprkaps_core::Rect;
use snaprkaps_record::{
    AudioConfig, AudioDeviceSelection, InkBoard, InkTool, RecordConfig, RecordFormat, RecordSize,
    RecordTarget, Recorder, INK_COLORS,
};

fn run_live_capture(format: RecordFormat, fps: u32, dir: &std::path::Path) {
    let (desktop, handles) = monitors::current();
    let Some(first) = handles.first() else {
        return;
    };
    let mon_rect = first.info.rect;
    if mon_rect.width() < 320 || mon_rect.height() < 240 {
        return;
    }
    let _ = &desktop;
    let region = Rect::from_size(mon_rect.left, mon_rect.top, 320, 240);
    let ink = Arc::new(Mutex::new(InkBoard::new()));
    {
        let mut b = ink.lock().expect("ink lock");
        b.begin_stroke(InkTool::Rect, INK_COLORS[1], 24.0, 24.0, 0);
        b.move_stroke(220.0, 180.0, 10);
        b.end_stroke();
        b.begin_stroke(InkTool::Pen, INK_COLORS[0], 40.0, 60.0, 20);
        b.move_stroke(180.0, 120.0, 30);
        b.end_stroke();
        b.begin_stroke(InkTool::Laser, INK_COLORS[0], 100.0, 100.0, 50);
        b.move_stroke(240.0, 140.0, 80);
        b.end_stroke();
    }

    let (tx, rx) = mpsc::channel();
    let cfg = RecordConfig {
        format,
        fps,
        output_dir: dir.to_path_buf(),
        target: RecordTarget::Region {
            rect: region,
            monitor_rect: mon_rect,
            hmonitor: first.handle.0 as isize,
        },
        audio: AudioConfig::default(),
        audio_devices: AudioDeviceSelection::default(),
        size: RecordSize::Original,
    };
    let rec = Recorder::start(cfg, Arc::clone(&ink), Instant::now(), move |res| {
        let _ = tx.send(res);
    });
    let start = Instant::now();
    while rec.stats().frames < 5 && start.elapsed() < Duration::from_secs(4) {
        std::thread::sleep(Duration::from_millis(30));
    }
    rec.stop();

    let out = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("worker completion")
        .expect("live recording succeeded");
    assert!(out.frames > 0, "expected >= 1 recorded frame");
    assert_eq!((out.thumbnail.width, out.thumbnail.height), (320, 240));
    let bytes = std::fs::read(&out.path).expect("output file exists");
    match format {
        RecordFormat::Mp4 => {
            assert!(bytes.len() > 512, "mp4 too small");
            assert_eq!(&bytes[4..8], b"ftyp");
            assert!(bytes.windows(4).any(|w| w == b"moov"));
        }
        RecordFormat::Gif => {
            assert!(bytes.starts_with(b"GIF89a"));
            assert!(bytes.windows(11).any(|w| w == b"NETSCAPE2.0"));
            assert_eq!(bytes.last().copied(), Some(0x3B));
        }
    }
}

#[test]
fn records_live_wgc_monitor_region_to_mp4_and_gif() {
    let dir = std::env::temp_dir().join(format!("snaprkaps-live-rec-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    run_live_capture(RecordFormat::Mp4, 30, &dir);
    run_live_capture(RecordFormat::Gif, 15, &dir);
    let _ = std::fs::remove_dir_all(&dir);
}
