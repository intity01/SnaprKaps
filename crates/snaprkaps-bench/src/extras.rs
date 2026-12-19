//! Runs the SNAPR-003 R11 measurements, each in its own SnaprKaps process with its own settings.
//! A capture whose clipboard picture has the wrong size counts as a failed run, so a fast
//! wrong answer cannot pass.

use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::app::{settings_text, start};
use crate::clip_read::{self, Picture};
use crate::extra::{Extra, Settings};
use crate::process::Snapr;
use crate::report::{json_number, Result as Measured};
use crate::run::{ms, one_capture, SETTLE, WAIT};
use crate::target::{self, TestWindows};
use crate::watch::{self, ClipboardWatch};
use crate::{input, Args};

/// The default frame's padding on both sides, in pixels.
const FRAME_ADDS: i32 = 128;
/// The capture R11 asks for.
const FULL: (i32, i32) = (1920, 1080);

fn measured(name: &'static str, runs: usize, extra: Extra) -> Measured {
    Measured {
        name,
        runs,
        extra: Some(extra),
        refresh_ms: watch::refresh_ms(),
        ..Default::default()
    }
}

fn expect_size(want: (i32, i32)) -> Result<Picture, &'static str> {
    match clip_read::picture() {
        Some(got) if got.size == want => Ok(got),
        Some(got) => {
            eprintln!("clipboard picture is {:?}, expected {want:?}", got.size);
            Err("the captured picture has the wrong size")
        }
        None => Err("no picture on the clipboard"),
    }
}

/// The covered window itself must be in the picture, not whatever lies on top of it.
fn expect_target(got: Picture) -> Result<(), &'static str> {
    let near = |(a, b): (u8, u8)| a.abs_diff(b) <= 2;
    if got.centre.into_iter().zip(target::COLOUR).all(near) {
        return Ok(());
    }
    eprintln!(
        "middle pixel is {:?}, expected {:?}",
        got.centre,
        target::COLOUR
    );
    Err("the picture is not of the covered window")
}

fn record(r: &mut Measured, run: usize, outcome: Result<f64, &'static str>) {
    match outcome {
        Ok(t) => r.up_to_clipboard.push(t),
        Err(step) => {
            r.failures += 1;
            eprintln!("run {}: {}: {step}", run + 1, r.name);
            watch::dismiss_snapr();
        }
    }
    sleep(SETTLE);
}

/// A 1920×1080 capture with the default frame, or with the blurred background.
pub fn framed(args: &Args, clip: &ClipboardWatch, blur: bool) -> Result<Measured, String> {
    let (w, h) = watch::primary_size();
    if w < FULL.0 || h < FULL.1 {
        return Err(format!("the frame scenario needs a {FULL:?} screen"));
    }
    let name = if blur {
        "snaprkaps-frame-blur"
    } else {
        "snaprkaps-frame"
    };
    let background = if blur { "background = \"blur\"\n" } else { "" };
    let text = format!(
        "{}[frame]\nenabled = true\n{background}",
        settings_text(None)
    );
    let (_snapr, _files) = start(args, name, &text)?;
    let mut r = measured(name, args.runs, Extra::Framed);
    for i in 0..args.runs {
        let shot = one_capture(
            clip,
            input::snapr_hotkey,
            watch::snaprkaps_overlay_visible,
            false,
            ((0, 0), (FULL.0 - 1, FULL.1 - 1)),
        )
        .and_then(|s| {
            expect_size((FULL.0 + FRAME_ADDS, FULL.1 + FRAME_ADDS))?;
            Ok(s.clipboard)
        });
        record(&mut r, i, shot);
    }
    Ok(r)
}

/// What a new SnaprKaps's first overlay showed.
struct FirstOverlay {
    /// The first app button's centre.
    at: (i32, i32),
    first_frame_apps: Option<f64>,
    /// First frame to the icons arriving.
    icons_ms: Option<f64>,
}

/// Opens the overlay, closes it again and reads what SnaprKaps reported about it.
fn find_app_button(trace: &Path) -> Result<FirstOverlay, String> {
    input::snapr_hotkey();
    watch::wait_until(WAIT, watch::snaprkaps_overlay_visible).ok_or("overlay never appeared")?;
    sleep(Duration::from_millis(300));
    watch::dismiss_snapr();
    watch::wait_until(WAIT, || !watch::snaprkaps_overlay_visible())
        .ok_or("overlay did not close on Esc")?;
    sleep(SETTLE);
    let lines = std::fs::read_to_string(trace).unwrap_or_default();
    let last = lines.lines().last().unwrap_or_default();
    match (json_number(last, "app_x"), json_number(last, "app_y")) {
        (Some(x), Some(y)) if x != 0.0 || y != 0.0 => Ok(FirstOverlay {
            at: (x as i32, y as i32),
            first_frame_apps: json_number(last, "first_frame_apps"),
            icons_ms: json_number(last, "icons_ms").filter(|ms| *ms > 0.0),
        }),
        _ => Err("SnaprKaps reported no app button on the bar".into()),
    }
}

fn one_click(clip: &ClipboardWatch, at: (i32, i32)) -> Result<f64, &'static str> {
    input::snapr_hotkey();
    watch::wait_until(WAIT, watch::snaprkaps_overlay_visible).ok_or("overlay never appeared")?;
    sleep(Duration::from_millis(150));
    input::press(at);
    clip.arm();
    let clicked = Instant::now();
    input::release(at);
    let copied = clip
        .wait(WAIT)
        .ok_or("no clipboard change after the click")?;
    Ok(ms(copied - clicked))
}

/// Clicks the app button of a 1280×800 test window that another window covers.
pub fn app_button(args: &Args, clip: &ClipboardWatch, frame: bool) -> Result<Measured, String> {
    let _windows = TestWindows::open()?;
    let name = if frame {
        "snaprkaps-app-button-frame"
    } else {
        "snaprkaps-app-button"
    };
    let mut text = format!(
        "{}pinned_apps = [\"{}\"]\n",
        settings_text(None),
        target::exe_name()?
    );
    let mut want = target::SIZE;
    if frame {
        text += "[frame]\nenabled = true\n";
        want = (want.0 + FRAME_ADDS, want.1 + FRAME_ADDS);
    }
    let (_snapr, files) = start(args, name, &text)?;
    let first = find_app_button(&files.trace)?;
    let extra = Extra::AppButton {
        first_frame_apps: first.first_frame_apps,
        icons_ms: first.icons_ms,
    };
    let mut r = measured(name, args.runs, extra);
    for i in 0..args.runs {
        let shot = one_click(clip, first.at).and_then(|t| {
            expect_target(expect_size(want)?)?;
            Ok(t)
        });
        record(&mut r, i, shot);
    }
    Ok(r)
}

/// Opens Settings from the tray menu and closes it; returns the click-to-window time.
fn open_and_close_settings(proc: &Snapr) -> Result<f64, &'static str> {
    let (w, h) = watch::primary_size();
    input::move_to((w / 2, h / 2));
    watch::open_tray_menu(proc.id()).ok_or("SnaprKaps's main window is gone")?;
    watch::wait_until(WAIT, || watch::menu_of(proc.id()).is_some())
        .ok_or("the tray menu did not open")?;
    // The menu window is visible a moment before Windows moves it into place.
    sleep(Duration::from_millis(300));
    let menu = watch::menu_of(proc.id()).ok_or("the tray menu closed on its own")?;
    let clicked = Instant::now();
    // Three items; the middle one is Settings.
    input::click(((menu.left + menu.right) / 2, (menu.top + menu.bottom) / 2));
    watch::wait_until(WAIT, || watch::visible(watch::EDITOR))
        .ok_or("no settings window after choosing Settings")?;
    let shown = ms(clicked.elapsed());
    sleep(Duration::from_millis(300));
    watch::close(watch::EDITOR);
    watch::wait_until(WAIT, || !watch::visible(watch::EDITOR))
        .ok_or("the settings window did not close")?;
    Ok(shown)
}

pub fn settings_window(args: &Args) -> Result<Measured, String> {
    let (proc, _files) = start(args, "snaprkaps-settings", &settings_text(None))?;
    let empty = Extra::Settings(Settings::default());
    let mut r = measured("snaprkaps-settings", args.runs, empty);
    let mut s = Settings::default();
    for i in 0..args.runs {
        match open_and_close_settings(&proc) {
            // Only the first window of this SnaprKaps starts the editor thread.
            Ok(t) if i == 0 => s.cold.push(t),
            Ok(t) => s.warm.push(t),
            Err(step) => {
                r.failures += 1;
                eprintln!("run {}: {}: {step}", i + 1, r.name);
                watch::dismiss_snapr();
                watch::close(watch::EDITOR);
            }
        }
        sleep(SETTLE);
    }
    sleep(Duration::from_secs(2));
    s.after_mb = proc.memory_mb().map(|(ws, _)| ws);
    r.extra = Some(Extra::Settings(s));
    Ok(r)
}
