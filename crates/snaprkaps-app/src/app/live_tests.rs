//! The capture bar on a real screen. Ignored: it needs a desktop session.

use snaprkaps_capture::monitors;
use snaprkaps_core::CaptureMode;
use snaprkaps_overlay::Overlay;
use snaprkaps_settings::Settings;

use super::warm_first_bar;
use crate::live_bench::{differ, wait, Scene};

#[test]
#[ignore = "covers the screen for a moment and captures it"]
fn bar_not_captured_capture_bar() {
    let scene = Scene::new();
    let clean = scene.grab();
    let mut overlay = Overlay::new().expect("overlay");
    let desktop = monitors::current().0;
    overlay.prepare(&scene.gpu, &desktop).expect("ready");
    let region = CaptureMode::Region;
    let bar = warm_first_bar(&mut overlay, &desktop, region, &[], &Settings::default());
    overlay
        .show(&scene.gpu, &desktop, Some(&bar.4), false)
        .expect("shown");
    wait(500);
    assert_eq!(differ(&clean, &scene.grab()), 0, "it is in a capture");
    let seen = scene.control(&[overlay.hwnd()], &clean, "capture");
    overlay.hide();
    assert!(seen[0] > 100_000, "control {seen:?}");
}
