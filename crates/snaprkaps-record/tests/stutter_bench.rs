//! Real-screen recording bench for SNAPR-015, run by `tasks/measure_recording.py`.
//! Ignored by default: it records the primary monitor for several seconds.
//!
//! Env: `SNAPR_BENCH_DIR` (output folder, required), `SNAPR_BENCH_FORMAT` (`mp4`|`gif`),
//! `SNAPR_BENCH_FPS`, `SNAPR_BENCH_SECS`, `SNAPR_BENCH_W` / `SNAPR_BENCH_H` (region size from the
//! monitor's top-left; default the whole monitor). Prints one `BENCH {json}` line.
#![cfg(windows)]

use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use snaprkaps_capture::monitors;
use snaprkaps_core::Rect;
use snaprkaps_record::{
    AudioConfig, AudioDeviceSelection, InkBoard, RecordConfig, RecordFormat, RecordTarget, Recorder,
};

/// CPU time (user + kernel) this process has used so far, in ms.
fn cpu_ms() -> u64 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let (mut c, mut e, mut k, mut u) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: the pseudo-handle of this process and four live out-parameters.
    if unsafe { GetProcessTimes(GetCurrentProcess(), &mut c, &mut e, &mut k, &mut u) }.is_err() {
        return 0;
    }
    let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    (t(k) + t(u)) / 10_000
}

fn env_u32(name: &str, default: u32) -> u32 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[test]
#[ignore = "records the real screen; run through tasks/measure_recording.py"]
fn stutter_bench_records_primary_monitor() {
    let dir = std::path::PathBuf::from(std::env::var("SNAPR_BENCH_DIR").expect("SNAPR_BENCH_DIR"));
    let format = match std::env::var("SNAPR_BENCH_FORMAT").as_deref() {
        Ok("gif") => RecordFormat::Gif,
        _ => RecordFormat::Mp4,
    };
    let fps = env_u32("SNAPR_BENCH_FPS", format.default_fps());
    let secs = env_u32("SNAPR_BENCH_SECS", 8);
    let (_desktop, handles) = monitors::current();
    let first = handles.first().expect("a monitor");
    let mon = first.info.rect;
    let w = env_u32("SNAPR_BENCH_W", mon.width() as u32) as i32;
    let h = env_u32("SNAPR_BENCH_H", mon.height() as u32) as i32;
    let cfg = RecordConfig {
        format,
        fps,
        output_dir: dir,
        target: RecordTarget::Region {
            rect: Rect::from_size(mon.left, mon.top, w, h),
            monitor_rect: mon,
            hmonitor: first.handle.0 as isize,
        },
        audio: AudioConfig::default(),
        audio_devices: AudioDeviceSelection::default(),
    };
    let ink = Arc::new(Mutex::new(InkBoard::new()));
    let (tx, rx) = mpsc::channel();
    let t0 = Instant::now();
    let cpu0 = cpu_ms();
    let rec = Recorder::start(cfg, ink, t0, move |res| {
        let _ = tx.send(res);
    });
    std::thread::sleep(Duration::from_secs(u64::from(secs)));
    let stats = rec.stats();
    let cpu = cpu_ms().saturating_sub(cpu0);
    rec.stop();
    let out = rx
        .recv_timeout(Duration::from_secs(30))
        .expect("worker completion")
        .expect("recording succeeded");
    println!(
        "BENCH {{\"path\": {:?}, \"wall_ms\": {}, \"elapsed_ms\": {}, \"frames\": {}, \"fps\": {}, \"w\": {}, \"h\": {}, \"cpu_ms\": {}}}",
        out.path.display().to_string(),
        t0.elapsed().as_millis(),
        stats.elapsed_ms,
        out.frames,
        fps,
        w,
        h,
        cpu
    );
}
