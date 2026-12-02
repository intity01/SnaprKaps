//! Running the measurements.

use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::report::Result as Measured;
use crate::watch::{self, ClipboardWatch};
use crate::{app, extras, input, Args, Target};

pub const SETTLE: Duration = Duration::from_millis(400);
pub const WAIT: Duration = Duration::from_secs(4);
/// Pause after the overlay appears before dragging, identical for both tools.
const BEFORE_DRAG: Duration = Duration::from_millis(150);

pub fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn is_snapr(r: &Measured) -> bool {
    r.name.starts_with("snaprkaps") || r.name.starts_with("SnaprKaps")
}

pub fn main(args: Args) -> i32 {
    watch::dpi_aware();
    eprintln!("snaprkaps-bench: moving the mouse and pressing keys; do not touch the mouse.");
    let clip = match ClipboardWatch::new() {
        Ok(c) => c,
        Err(e) => return fail(&format!("cannot watch the clipboard: {e}")),
    };
    let mut results = Vec::new();
    for t in &args.targets {
        let r = match t {
            Target::Snapr => app::bench(&args, &clip, false).and_then(|plain| {
                results.push(plain);
                if args.scenario.autosave {
                    sleep(Duration::from_secs(1));
                    app::bench(&args, &clip, true).map(Some)
                } else {
                    Ok(None)
                }
            }),
            Target::SnippingTool => Ok(Some(bench_snipping_tool(&args, &clip))),
        };
        match r {
            Ok(Some(r)) => results.push(r),
            Ok(None) => {}
            Err(e) => return fail(&e),
        }
    }
    if args.targets.contains(&Target::Snapr) {
        if let Err(e) = extra_scenarios(&args, &clip, &mut results) {
            return fail(&e);
        }
    }
    let json: Vec<String> = results.iter().map(|r| r.to_json(is_snapr(r))).collect();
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
    for r in results.iter().filter(|r| is_snapr(r)) {
        eprintln!("{}:", r.name);
        for c in r.checks() {
            let v = c.value.map_or("n/a".into(), |v| format!("{v:.2}"));
            eprintln!(
                "{} {:<62} {:>8} (limit {:.2})",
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

fn extra_scenarios(
    args: &Args,
    clip: &ClipboardWatch,
    results: &mut Vec<Measured>,
) -> std::result::Result<(), String> {
    for blur in [false, true].into_iter().filter(|_| args.scenario.frame) {
        sleep(Duration::from_secs(1));
        results.push(extras::framed(args, clip, blur)?);
    }
    for frame in [false, true]
        .into_iter()
        .filter(|_| args.scenario.app_button)
    {
        sleep(Duration::from_secs(1));
        results.push(extras::app_button(args, clip, frame)?);
    }
    if args.scenario.settings {
        sleep(Duration::from_secs(1));
        results.push(extras::settings_window(args)?);
    }
    Ok(())
}

fn fail(msg: &str) -> i32 {
    eprintln!("snaprkaps-bench: {msg}");
    2
}

pub type Drag = ((i32, i32), (i32, i32));

/// A region in the middle of the primary monitor (the capture benchmark).
pub fn drag_points() -> Drag {
    let (w, h) = watch::primary_size();
    ((w / 5, h / 5), (w * 3 / 5, h * 3 / 5))
}

/// Corner to corner of the primary monitor: a full-size image (the editor rounds, R10 asks
/// for pen frames on a 1920×1080 image).
pub fn full_screen_points() -> Drag {
    let (w, h) = watch::primary_size();
    ((0, 0), (w - 1, h - 1))
}

/// One capture as seen from outside, in milliseconds.
pub struct Shot {
    pub visible: f64,
    pub clipboard: f64,
    /// Release → SnaprKaps's toast visible, when asked for.
    pub toast: Option<f64>,
}

/// Presses the hotkey, waits for the overlay, drags, and times the release → clipboard (and
/// → toast). It drags only once the overlay is up, so the drag never lands on another app.
/// On failure, says which step did not happen.
pub fn one_capture(
    clip: &ClipboardWatch,
    press: impl Fn(),
    overlay_up: impl FnMut() -> bool,
    toast: bool,
    (from, to): Drag,
) -> std::result::Result<Shot, &'static str> {
    clip.arm();
    input::clear_blocked();
    let t_key = Instant::now();
    press();
    if input::was_blocked() {
        return Err("SendInput blocked (ERROR_ACCESS_DENIED / UIPI — close Roblox/Task Manager/AnyDesk or run from an elevated focused terminal)");
    }
    let t_visible = watch::wait_until(WAIT, overlay_up).ok_or("overlay never appeared")?;
    sleep(BEFORE_DRAG);
    input::drag_to_release(from, to, 20, 8);
    clip.arm();
    let t_up = Instant::now();
    input::release(to);
    let t_clip = clip.wait(WAIT).ok_or("no clipboard change after release")?;
    let toast = if toast {
        let t = watch::wait_until(WAIT, || watch::visible(watch::TOAST))
            .ok_or("toast never appeared")?;
        Some(ms(t - t_up))
    } else {
        None
    };
    Ok(Shot {
        visible: ms(t_visible - t_key),
        clipboard: ms(t_clip - t_up),
        toast,
    })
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
        match one_capture(clip, input::snipping_tool_hotkey, up, false, drag_points()) {
            Ok(s) => {
                r.key_to_visible.push(s.visible);
                r.up_to_clipboard.push(s.clipboard);
            }
            Err(step) => {
                r.failures += 1;
                eprintln!("run {}: Snipping Tool: {step}", i + 1);
                // Only into the Snipping Tool's own full-screen overlay.
                if watch::fullscreen_foreground_other_than(before) {
                    input::escape();
                }
            }
        }
        sleep(Duration::from_millis(1500));
    }
    r
}
