//! Draws the capture bar with the real code on the software device and measures the picture.
//! To see it beside the mock-up, put `photo.raw`, `white.raw` and `code.raw` (1400x860 BGRA) in a
//! folder and run:
//! `SNAPR_PREVIEW=<folder> cargo test -p snaprkaps-overlay -- --ignored preview`

use std::time::{Duration, Instant};

use snaprkaps_core::apps_list::{AppGroup, AppWindow};
use snaprkaps_core::bar::{self, BarInput, BarKeyText, BarLayout, BarStyle, PopupKind};
use snaprkaps_core::glass::contrast;
use snaprkaps_core::{CaptureMode, Monitor, Point, Rect};

use crate::bar_layer::{BarLayer, BarView};
use crate::bar_look::BarLook;
use crate::glass::bench::Bench;

const W: i32 = 1400;
const H: i32 = 860;

fn apps() -> Vec<AppGroup> {
    ["Chrome", "Figma", "Notes"]
        .iter()
        .enumerate()
        .map(|(i, name)| AppGroup {
            exe_name: format!("{name}.exe"),
            display_name: (*name).into(),
            windows: (0..1 + usize::from(i == 1))
                .map(|w| AppWindow {
                    hwnd: (i * 10 + w) as isize,
                    exe_name: format!("{name}.exe"),
                    display_name: (*name).into(),
                    title: format!("{name} window {w}"),
                    z_order: w,
                })
                .collect(),
        })
        .collect()
}

pub(crate) fn layout(dpi: u32, menu: bool) -> BarLayout {
    layout_with(dpi, menu, &[])
}

pub(crate) fn layout_with(dpi: u32, menu: bool, extra: &[bar::BarItem]) -> BarLayout {
    let keys = BarKeyText {
        region: "1".into(),
        window: "2".into(),
        fullscreen: "3".into(),
        screens: ["F1", "F2", "F3", "F4"].map(String::from),
        all_screens: "A".into(),
        cancel: "Esc".into(),
        ..Default::default()
    };
    let apps = apps();
    let input = BarInput {
        monitor: Monitor {
            rect: Rect::from_size(0, 0, W, H),
            dpi,
            primary: true,
        },
        monitor_count: 2,
        mode: CaptureMode::Region,
        apps: &apps,
        thai: false,
        style: BarStyle {
            merge_monitors: menu,
            at: Some(Point::new(370, 650)),
            ..Default::default()
        },
        keys: &keys,
        extra_items: extra,
    };
    let built = bar::build_bar(&input, None);
    if !menu {
        return built;
    }
    let anchor = built
        .items
        .iter()
        .find(|(it, _)| it.action == bar::BarAction::OpenMonitors)
        .map(|(_, r)| *r)
        .expect("screens button");
    bar::build_bar(&input, Some((&PopupKind::Monitors, anchor)))
}

fn view(layout: &BarLayout, hover: Option<Point>) -> BarView<'_> {
    BarView {
        layout,
        hover,
        dim_idle: false,
        animate: true,
        pressed: false,
    }
}

/// The overlay's picture: `behind` under the veil, with the bar at rest on it.
pub(crate) fn drawn(
    behind: &[u8],
    layout: &BarLayout,
    hover: Option<Point>,
    solid: bool,
) -> Vec<u8> {
    let b = Bench::new(W as u32, H as u32);
    let mut look = BarLook::new(&b.dc).expect("look");
    let picture = b.picture(behind);
    let under = (!solid).then_some(&picture);
    let origin = Point::default();
    look.prepare(&b.dc, under, layout, origin).expect("ready");
    let t0 = Instant::now();
    let layer = BarLayer::new(&view(layout, hover), solid, t0);
    let now = t0 + Duration::from_secs(5);
    let full = Rect::from_size(0, 0, W, H);
    b.draw(|dc| {
        let p = crate::glass::Painter::new(dc, &b.kit, 1.0, (0.0, 0.0));
        let all = crate::glass::Area::new(0.0, 0.0, W as f32, H as f32);
        p.picture(&picture, all, true);
        p.fill(all, 0.0, [0.0, 0.0, 0.0, crate::render_init::DIM_MAX_ALPHA]);
        p.end();
        assert!(layer.draw(dc, &look, hover, origin, now, (full, 1.0)));
    });
    assert!(!layer.running(now), "a bar at rest asks for no more frames");
    b.pixels()
}

/// White, dark code lines and a busy photo-like picture.
pub(crate) fn backdrops() -> [(&'static str, Vec<u8>); 3] {
    let make = |f: &dyn Fn(i32, i32) -> [u8; 3]| -> Vec<u8> {
        (0..H)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let [r, g, b] = f(x, y);
                [b, g, r, 255]
            })
            .collect()
    };
    [
        ("white", make(&|_, _| [255; 3])),
        (
            "code",
            make(&|x, y| {
                if y % 20 < 11 && (x / 9) % 3 > 0 {
                    [212; 3]
                } else {
                    [30; 3]
                }
            }),
        ),
        (
            "photo",
            make(&|x, y| match (x / 70 + y / 40) % 4 {
                0 => [250, 214, 120],
                1 => [40, 90, 160],
                2 => [235, 240, 250],
                _ => [120, 40, 60],
            }),
        ),
    ]
}

pub(crate) fn at(px: &[u8], x: i32, y: i32) -> [f32; 3] {
    let i = ((y * W + x) * 4) as usize;
    [px[i + 2], px[i + 1], px[i]].map(|v| f32::from(v) / 255.0)
}

/// The contrast between the brightest stroke inside `ink` and the brightest ground around it
/// within `ground`, read from the picture.
fn worst(px: &[u8], ink: Rect, ground: Rect) -> f32 {
    let light = |r: Rect, skip: Option<Rect>| {
        (r.top..r.bottom)
            .flat_map(|y| (r.left..r.right).map(move |x| Point::new(x, y)))
            .filter(|p| !skip.is_some_and(|s| s.contains(*p)))
            .map(|p| at(px, p.x, p.y))
            .max_by(|a, b| a.iter().sum::<f32>().total_cmp(&b.iter().sum::<f32>()))
            .expect("pixels")
    };
    contrast(light(ink, None), light(ground, Some(ink)))
}

/// Record or Copy text, on or off.
pub(crate) fn toggle(icon: bar::BarIcon, active: bool) -> bar::BarItem {
    bar::BarItem {
        id: 800,
        icon,
        active,
        separator_before: true,
        action: bar::BarAction::Custom(800),
        ..layout(96, false).items[0].0.clone()
    }
}

fn inset(r: Rect, x: i32, y: i32) -> Rect {
    Rect::new(r.left + x, r.top + y, r.right - x, r.bottom - y)
}

#[test]
fn glass_contrast_icons_and_words_read_over_every_backdrop() {
    let on = [
        toggle(bar::BarIcon::Record, true),
        toggle(bar::BarIcon::Ocr, false),
    ];
    let l = layout_with(96, true, &on);
    for (name, behind) in backdrops() {
        for solid in [false, true] {
            let px = drawn(&behind, &l, None, solid);
            for (item, r) in &l.items {
                // A letter sits on its own plate; its badge is in the lower right corner.
                let (ink, ground) = if item.icon == bar::BarIcon::App {
                    (inset(*r, 14, 14), inset(*r, 10, 12))
                } else {
                    (inset(*r, 9, 9), inset(*r, 5, 5))
                };
                let got = worst(&px, ink, ground);
                assert!(got >= 3.0, "{name}, {}: {got}", item.label);
            }
            for row in &l.popup_items {
                let r = row.rect;
                for (from, to, what) in [(44, 180, "name"), (190, 226, "key")] {
                    let ground = Rect::new(r.left + from, r.top + 3, r.left + to, r.bottom - 3);
                    let got = worst(&px, inset(ground, 0, 6), ground);
                    assert!(got >= 4.5, "{name}, {what} of {}: {got}", row.label);
                }
            }
        }
    }
}

#[test]
fn glass_still_bar_asks_for_no_frames_until_something_changes() {
    let l = layout(96, false);
    let t0 = Instant::now();
    let mut layer = BarLayer::new(&view(&l, None), false, t0);
    assert!(!layer.running(t0));
    let mut moved = l.clone();
    moved.items[0].0.active = false;
    moved.items[1].0.active = true;
    layer.advance(&view(&moved, None), false, t0);
    assert!(layer.running(t0 + Duration::from_millis(499)));
    assert!(!layer.running(t0 + Duration::from_millis(500)));
    let still = BarView {
        animate: false,
        ..view(&l, None)
    };
    layer.advance(&still, false, t0);
    assert!(!layer.running(t0), "at once when animations are off");
}

#[test]
fn glass_solid_bar_keeps_every_icon_where_it_was() {
    let l = layout(96, false);
    let [(_, white), ..] = backdrops();
    let (glass, solid) = (
        drawn(&white, &l, None, false),
        drawn(&white, &l, None, true),
    );
    let bright = |px: &[u8], x, y| at(px, x, y).iter().all(|v| *v > 0.86);
    let b = l.items[0].1;
    let mut inked = 0;
    for y in b.top + 8..b.bottom - 8 {
        for x in l.bar_rect.left + 60..l.bar_rect.right - 10 {
            assert_eq!(bright(&glass, x, y), bright(&solid, x, y), "{x},{y}");
            inked += usize::from(bright(&solid, x, y));
        }
    }
    assert!(inked > 200, "{inked}");
}

#[test]
#[ignore = "writes pictures for a look beside the mock-up"]
fn preview() {
    let dir = std::path::PathBuf::from(std::env::var("SNAPR_PREVIEW").expect("SNAPR_PREVIEW"));
    for name in ["photo", "white", "code"] {
        let behind = std::fs::read(dir.join(format!("{name}.raw"))).expect("backdrop");
        for (kind, dpi, menu, hover, solid) in [
            ("bar", 96, false, None, false),
            ("tip", 96, false, Some(3), false),
            ("menu", 96, true, None, false),
            ("big", 144, false, None, false),
            ("solid", 96, false, None, true),
        ] {
            let l = layout(dpi, menu);
            let p = hover.map(|i: usize| {
                let r = l.items[i].1;
                Point::new(r.left + r.width() / 2, r.top + 30)
            });
            let px = drawn(&behind, &l, p, solid);
            std::fs::write(dir.join(format!("build-{name}-{kind}.raw")), px).expect("written");
        }
    }
}
