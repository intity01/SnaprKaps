//! Running the measurements.

use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::process::{self, Snapr};
use crate::report::{json_number, Result as Measured};
use crate::watch::{self, ClipboardWatch};
use crate::{input, Args, Target};

const SETTLE: Duration = Duration::from_millis(400);
const WAIT: Duration = Duration::from_secs(4);
/// Pause after the overlay appears before dragging, identical for both tools.
const BEFORE_DRAG: Duration = Duration::from_millis(150);

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

pub fn main(args: Args) -> i32 {
    watch::dpi_aware();
    eprintln!("snapr-bench: moving the mouse and pressing keys; do not touch the mouse.");
    let clip = match ClipboardWatch::new() {
        Ok(c) => c,
        Err(e) => return fail(&format!("cannot watch the clipboard: {e}")),
    };
    let mut results = Vec::new();
    for t in &args.targets {
        let r = match t {
            Target::Snapr => bench_snapr(&args, &clip),
            Target::SnippingTool => Ok(bench_snipping_tool(&args, &clip)),
        };
        match r {
            Ok(r) => results.push(r),
            Err(e) => return fail(&e),
        }
    }
    let json: Vec<String> = results
        .iter()
        .map(|r| r.to_json(r.name == "snapr"))
        .collect();
    let out = format!("{{\"results\":[{}]}}", json.join(","));
    println!("{out}");
    if let Some(path) = &args.json {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(path, &out) {
            return fail(&format!("cannot write {}: {e}", path.display()));
        }
    }
    let mut ok = true;
    for r in results.iter().filter(|r| r.name == "snapr") {
        for c in r.checks() {
            let v = c.value.map_or("n/a".into(), |v| format!("{v:.2}"));
            eprintln!(
                "{} {:<48} {:>8} (limit {:.2})",
                if c.pass { "PASS" } else { "FAIL" },
                c.name,
                v,
                c.limit
            );
            ok &= c.pass;
        }
    }
    if args.assert && !ok {
        1
    } else {
        0
    }
}

fn fail(msg: &str) -> i32 {
    eprintln!("snapr-bench: {msg}");
    2
}

fn drag_points() -> ((i32, i32), (i32, i32)) {
    let (w, h) = watch::primary_size();
    ((w / 5, h / 5), (w * 3 / 5, h * 3 / 5))
}

/// Presses the hotkey, waits for the overlay, drags, and times the release → clipboard.
/// On failure, says which step did not happen.
fn one_capture(
    clip: &ClipboardWatch,
    press: impl Fn(),
    overlay_up: impl FnMut() -> bool,
) -> std::result::Result<(f64, f64), &'static str> {
    clip.arm();
    let t_key = Instant::now();
    press();
    let t_visible = watch::wait_until(WAIT, overlay_up).ok_or("overlay never appeared")?;
    sleep(BEFORE_DRAG);
    let (from, to) = drag_points();
    input::drag_to_release(from, to, 20, 8);
    clip.arm();
    let t_up = Instant::now();
    input::release(to);
    let t_clip = clip.wait(WAIT).ok_or("no clipboard change after release")?;
    Ok((ms(t_visible - t_key), ms(t_clip - t_up)))
}

fn bench_snapr(args: &Args, clip: &ClipboardWatch) -> std::result::Result<Measured, String> {
    if process::already_running() {
        return Err("snapr is already running; quit it from the tray first".into());
    }
    let app = args
        .app
        .clone()
        .or_else(process::default_app)
        .ok_or("snapr.exe not found; build it or pass --app")?;
    let trace = std::env::temp_dir().join(format!("snapr-bench-{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&trace);
    let mut snapr =
        Snapr::launch(&app, &trace).map_err(|e| format!("cannot start {}: {e}", app.display()))?;
    sleep(Duration::from_millis(1500));
    if !snapr.is_alive() {
        return Err("snapr exited at startup".into());
    }
    let mut r = Measured {
        name: "snapr",
        runs: args.runs,
        refresh_ms: watch::refresh_ms(),
        ..Default::default()
    };
    for i in 0..args.runs {
        match one_capture(clip, input::snapr_hotkey, watch::snapr_overlay_visible) {
            Ok((visible, clipboard)) => {
                r.key_to_visible.push(visible);
                r.up_to_clipboard.push(clipboard);
            }
            Err(step) => {
                r.failures += 1;
                eprintln!("run {}: snapr: {step}", i + 1);
                input::escape();
            }
        }
        sleep(SETTLE);
    }
    sleep(Duration::from_secs(2));
    if let Some((ws, private)) = snapr.memory_mb() {
        r.idle_mb = Some(ws);
        r.idle_private_mb = Some(private);
    }
    drop(snapr);
    let lines = std::fs::read_to_string(&trace).unwrap_or_default();
    for line in lines.lines() {
        if line.contains("\"copied\":false") {
            eprintln!("snapr reported a capture it could not copy: {line}");
        }
        let n = |k: &str| json_number(line, k);
        if let (Some(o), Some(c), Some(f)) = (
            n("hotkey_to_overlay_ms"),
            n("up_to_clipboard_ms"),
            n("max_frame_ms"),
        ) {
            r.internal_overlay.push(o);
            r.internal_clipboard.push(c);
            r.max_frame.push(f);
        }
    }
    let _ = std::fs::remove_file(&trace);
    Ok(r)
}

fn bench_snipping_tool(args: &Args, clip: &ClipboardWatch) -> Measured {
    let mut r = Measured {
        name: "snipping-tool",
        runs: args.runs,
        refresh_ms: watch::refresh_ms(),
        ..Default::default()
    };
    for i in 0..args.runs {
        let before = watch::foreground();
        let up = || watch::fullscreen_foreground_other_than(before);
        match one_capture(clip, input::snipping_tool_hotkey, up) {
            Ok((visible, clipboard)) => {
                r.key_to_visible.push(visible);
                r.up_to_clipboard.push(clipboard);
            }
            Err(step) => {
                r.failures += 1;
                eprintln!("run {}: Snipping Tool: {step}", i + 1);
                input::escape();
            }
        }
        sleep(Duration::from_millis(1500));
    }
    r
}
