//! The recording bar on a real screen. Ignored: these need a desktop session.

use std::time::Instant;

use snaprkaps_core::Rect;
use snaprkaps_overlay::live::Stage;
use windows::Win32::Foundation::{FILETIME, HWND, LPARAM, WPARAM};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
use windows::Win32::UI::WindowsAndMessaging::{SendMessageW, WM_MOUSEMOVE};

use super::bar_cmd::{BarPhase, BarViewState, Menu};
use super::bar_win::{RecBarWin, BAR};
use super::steps::tests::{in_phase, ready_view, saved_view};
use crate::live_bench::{place, wait, windows_of, Scene, QUIET};

const CLASS: &str = "SnaprKaps.rec.bar";

fn open(scene: &Scene, view: BarViewState) -> (RecBarWin, Rect) {
    let r = scene.rect;
    let target = Rect::from_size(r.left + 350, r.top + 120, 700, 480);
    let bar = RecBarWin::create((HWND::default(), 0), target, view, Some(scene.gpu.clone()))
        .expect("bar");
    (bar, target)
}

/// Rests the pointer on part `i`, so that its name shows.
fn point(i: usize) {
    BAR.with_borrow_mut(|b| {
        let b = b.as_mut().expect("bar");
        let at = b.bar.sheet.parts[i].area.centre();
        let sheet = b.bar.sheet.clone();
        b.bar.motion.point(Some(at), &sheet, Instant::now());
        b.step();
    });
}

fn drawn() -> u32 {
    BAR.with_borrow(|b| b.as_ref().map_or(0, |b| b.bar.drawn))
}

#[test]
#[ignore = "shows windows and captures the screen"]
fn bar_not_captured_recording_bar_lists_names_and_number() {
    let scene = Scene::new();
    let clean = scene.grab();
    scene.check_clean(&clean, &[QUIET], "nothing");
    let video = BarViewState {
        menu: Some(Menu::Video),
        ..ready_view()
    };
    let mut draw = in_phase(BarPhase::Recording);
    (draw.draw_on, draw.audio.mic) = (true, true);
    for (name, view, count) in [
        ("ready", ready_view(), false),
        ("video", video, false),
        ("count", in_phase(BarPhase::Countdown), true),
        ("draw", draw, false),
        ("saved", saved_view(), false),
    ] {
        let (bar, target) = open(&scene, ready_view());
        bar.update(view);
        bar.count(target, count.then_some(3));
        wait(700);
        point(if name == "ready" { 4 } else { 1 });
        wait(1400);
        let windows = windows_of(CLASS);
        let panels = usize::from(matches!(name, "video" | "draw")) * 2;
        assert_eq!(windows.len(), 2 + panels + usize::from(count), "{name}");
        if count {
            let middle = |r: Rect| (r.left + r.right, r.top + r.bottom);
            let mut all = windows.iter().map(|w| middle(place(*w)));
            assert!(all.any(|at| at == middle(target)), "number off the middle");
        }
        let areas: Vec<Rect> = windows.iter().map(|w| scene.area(*w)).collect();
        assert!(areas.iter().all(|r| r.bottom <= QUIET.bottom), "{areas:?}");
        scene.check_clean(&clean, &areas, name);
        let seen = scene.control(&windows, &clean, name);
        assert!(seen.iter().all(|n| *n > 2000), "{name}: control {seen:?}");
        drop(bar);
        wait(100);
        assert!(windows_of(CLASS).is_empty());
    }
}

/// Processor time of this process so far, in milliseconds.
fn cpu_ms() -> f64 {
    let mut t = [FILETIME::default(); 4];
    let [a, b, c, d] = &mut t;
    // SAFETY: live out values for our own process.
    unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) }.expect("times");
    let ms = |f: &FILETIME| {
        ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e4
    };
    ms(&t[2]) + ms(&t[3])
}

/// Memory that belongs to this process alone.
fn private_mb() -> f64 {
    let mut m = PROCESS_MEMORY_COUNTERS_EX::default();
    let size = std::mem::size_of_val(&m) as u32;
    // SAFETY: the larger struct starts with the smaller one, and its size is given.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&raw mut m).cast(), size) };
    assert!(ok.as_bool());
    m.PrivateUsage as f64 / 1_048_576.0
}

#[test]
#[ignore = "shows windows"]
fn glass_still_recording_bar_on_screen_draws_nothing_at_rest() {
    let scene = Scene::new();
    let cold = private_mb();
    // In the app the capture bar always comes first, and loads Direct2D and the fonts.
    drop(Stage::new(&scene.gpu).expect("stage"));
    wait(300);
    let before = private_mb();
    println!("{:.1} MB for Direct2D and fonts", before - cold);
    let (bar, _) = open(&scene, ready_view());
    wait(1500);
    let more = private_mb() - before;
    println!("{more:.1} MB more with the bar");
    assert!(more <= 25.0);
    let (rest, n) = measured(&bar, 4, |_| {});
    assert_eq!(n, 0, "a bar at rest is not drawn again");

    let mut live = in_phase(BarPhase::Recording);
    live.audio.mic = true;
    bar.update(live.clone());
    wait(1000);
    let (busy, n) = measured(&bar, 10, |i| {
        live.elapsed_ms += 100;
        bar.update(live.clone());
        bar.hear((i * 7 % 10) as f32 / 10.0);
    });
    let cores = std::thread::available_parallelism().map_or(1, usize::from) as f64;
    let machine = busy / cores;
    println!(
        "at rest {rest:.2}% of a core; recording with sound {busy:.2}% of a core = \
         {machine:.3}% of {cores} cores, {n} drawings in 10 s"
    );
    assert!(machine <= 1.0);

    // A mouse that reports every few milliseconds for half a second.
    let (hwnd, from) = (
        BAR.with_borrow(|b| b.as_ref().map(|b| b.bar.win.0)),
        drawn(),
    );
    for i in 0..250 {
        let at = LPARAM((20 << 16) | (40 + i % 200));
        // SAFETY: our own window, on this thread.
        unsafe { SendMessageW(hwnd.expect("bar"), WM_MOUSEMOVE, Some(WPARAM(0)), Some(at)) };
        // No message loop here: Windows would report that the real pointer is elsewhere.
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    let n = drawn() - from;
    assert!((5..80).contains(&n), "{n} drawings for 250 moves");
}

/// Processor use in percent of one core, and the drawings made, over `secs` seconds without the
/// real pointer on the bar. `each` runs four times a second.
fn measured(bar: &RecBarWin, secs: u64, mut each: impl FnMut(u64)) -> (f64, u32) {
    for _ in 0..6 {
        let (n, t, mut near) = (drawn(), cpu_ms(), false);
        for i in 0..secs * 4 {
            each(i);
            for _ in 0..10 {
                wait(25);
                near |= bar.contains_cursor();
            }
        }
        if !near {
            return ((cpu_ms() - t) / (secs * 10) as f64, drawn() - n);
        }
        println!("the pointer came over the bar: once more");
        wait(1500);
    }
    panic!("keep the pointer off the bar and run this again");
}
