//! Record and Copy text on the capture bar: a press must show.

use snaprkaps_core::bar::{BarIcon, BarLayout};

use crate::bar_preview_tests::{at, backdrops, drawn, layout_with, toggle};

#[test]
fn glass_record_and_copy_text_show_when_they_are_on() {
    let [(_, white), ..] = backdrops();
    for icon in [BarIcon::Record, BarIcon::Ocr] {
        let item = |active| toggle(icon, active);
        let off = layout_with(96, false, &[item(false)]);
        let on = layout_with(96, false, &[item(true)]);
        let find = |l: &BarLayout| l.items.iter().find(|(it, _)| it.icon == icon).map(|i| i.1);
        let cell = find(&on)
            .filter(|c| find(&off) == Some(*c))
            .expect("same place");
        let (a, b) = (
            drawn(&white, &off, None, false),
            drawn(&white, &on, None, false),
        );
        let spots =
            (cell.top..cell.bottom).flat_map(|y| (cell.left..cell.right).map(move |x| (x, y)));
        let changed = spots.filter(|&(x, y)| at(&a, x, y) != at(&b, x, y)).count();
        assert!(
            changed > 40,
            "{icon:?} looks the same on and off: {changed}"
        );
    }
}

#[test]
#[ignore = "writes pictures of the bar with Record and then Copy text on"]
fn preview_toggles() {
    let dir = std::path::PathBuf::from(std::env::var("SNAPR_PREVIEW").expect("SNAPR_PREVIEW"));
    for (icon, name) in [(BarIcon::Record, "record"), (BarIcon::Ocr, "ocr")] {
        let l = layout_with(96, false, &[toggle(icon, true)]);
        for (ground, behind) in backdrops() {
            let px = drawn(&behind, &l, None, false);
            std::fs::write(dir.join(format!("on-{name}-{ground}.raw")), px).expect("written");
        }
    }
}
