//! Opens a real editor window on a drawn sample picture, so a script can look at it:
//! `SNAPR_SHOW_MS=20000 cargo test -p snaprkaps-editor -- --ignored show_editor`

use std::time::{Duration, Instant};

use snaprkaps_annotate::Image;

use crate::{Config, Editors};

#[test]
#[ignore = "opens a window for SNAPR_SHOW_MS milliseconds"]
fn show_editor() {
    let Some(ms) = std::env::var("SNAPR_SHOW_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
    else {
        return;
    };
    let mut config = Config::default();
    config.frame.enabled = true;
    // A flat green picture with a lighter block, B G R A.
    let (width, height) = (640u32, 360u32);
    let data = (0..width * height)
        .flat_map(|i| {
            let (x, y) = (i % width, i / width);
            if (80..560).contains(&x) && (60..300).contains(&y) {
                [0xDC, 0xE3, 0xE6, 0xFF]
            } else {
                [0x40, 0x80, 0x20, 0xFF]
            }
        })
        .collect();
    let picture = Image::from_bgra(width, height, data).expect("sample");
    let editors = Editors::start(config).expect("editor thread");
    assert!(editors.open(picture, snaprkaps_annotate::Cut::Rect, Instant::now()));
    std::thread::sleep(Duration::from_millis(ms));
}
