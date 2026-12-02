//! Editor rounds: capture the whole primary monitor, click the toast, draw one pen stroke,
//! close the editor window.
//!
//! The first round opens the first editor of the process (cold); the rest are warm. The pen
//! drag is sent only when the editor window is in front, so it can never draw on another app.

use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::input;
use crate::process::Snapr;
use crate::report::Editor;
use crate::run::{full_screen_points, ms, one_capture, SETTLE, WAIT};
use crate::watch::{self, ClipboardWatch};

pub fn rounds(runs: usize, clip: &ClipboardWatch, proc: &Snapr) -> Editor {
    let mut e = Editor {
        rounds: runs,
        ..Default::default()
    };
    for i in 0..runs {
        if let Err(step) = one_round(clip, &mut e) {
            e.failures += 1;
            eprintln!("editor round {}: {step}", i + 1);
            watch::dismiss_snapr();
            watch::close(watch::EDITOR);
        }
        sleep(SETTLE);
    }
    sleep(Duration::from_secs(2));
    if let Some((ws, private)) = proc.memory_mb() {
        e.after_mb = Some(ws);
        e.after_private_mb = Some(private);
    }
    e
}

fn center(r: windows::Win32::Foundation::RECT) -> (i32, i32) {
    ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
}

fn one_round(clip: &ClipboardWatch, e: &mut Editor) -> Result<(), &'static str> {
    one_capture(
        clip,
        input::snapr_hotkey,
        watch::snaprkaps_overlay_visible,
        true,
        full_screen_points(),
    )?;
    let toast = watch::window_rect(watch::TOAST).ok_or("the toast was gone before the click")?;
    let t_click = Instant::now();
    input::click(center(toast));
    let shown = watch::wait_until(WAIT, || watch::visible(watch::EDITOR))
        .ok_or("no editor window after clicking the toast")?;
    e.click_to_visible.push(ms(shown - t_click));
    sleep(Duration::from_millis(400));
    if !watch::foreground_is(watch::EDITOR) {
        watch::close(watch::EDITOR);
        return Err("the editor window did not come to the front; no pen stroke sent");
    }
    input::pen_tool();
    sleep(Duration::from_millis(100));
    let c = watch::client_rect(watch::EDITOR).ok_or("the editor window closed")?;
    let (cx, cy) = center(c);
    let (from, to) = ((cx - 200, cy - 60), (cx + 200, cy + 60));
    // One move per millisecond for 0.5 s, like a 1000 Hz mouse, so the editor is never
    // waiting for input longer than one refresh.
    let input_gap = input::drag_paced(from, to, 500, Duration::from_millis(1));
    e.pen_input_max_gap.push(input_gap);
    input::release(to);
    sleep(Duration::from_millis(300));
    watch::close(watch::EDITOR);
    watch::wait_until(WAIT, || !watch::visible(watch::EDITOR))
        .ok_or("the editor window did not close")?;
    Ok(())
}
