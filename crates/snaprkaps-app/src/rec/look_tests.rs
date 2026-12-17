//! Draws the recording bar with the real code on the software device and measures the picture.
//! To see it beside the mock-up, put `photo.raw`, `white.raw` and `code.raw` (1400x860 BGRA) in a
//! folder and run:
//! `SNAPR_PREVIEW=<folder> cargo test -p snaprkaps-app -- --ignored preview`

use std::time::{Duration, Instant};

use snaprkaps_core::glass::{contrast, MENU_GAP, MENU_SOLID, TIP_GAP, TIP_H};
use snaprkaps_core::Rect;
use snaprkaps_overlay::glass::bench::Bench;
use snaprkaps_overlay::glass::{tip_width, Area, Backdrop, Painter, Shadow};

use super::bar_cmd::{BarPhase, BarViewState, DeviceMenu, Menu};
use super::motion::{Frame, Motion};
use super::paint::{self, Extras};
use super::sheet::{Sheet, What};
use super::steps::tests::{failed_view, in_phase, ready_view, saved_view};
use super::{panels, steps};

const W: i32 = 1400;
const H: i32 = 860;
const TOP: f32 = 650.0;

struct Shot {
    px: Vec<u8>,
    /// Every sheet with its top left corner in the picture.
    sheets: Vec<(Sheet, (f32, f32))>,
}

fn rest(sheet: &Sheet, pointed: Option<(f32, f32)>) -> Frame {
    let t0 = Instant::now();
    let mut m = Motion::new(sheet, sheet.w, 0, false, true, t0);
    m.point(pointed, sheet, t0);
    let later = t0 + Duration::from_secs(5);
    assert!(m.next(later).is_none(), "at rest it asks for no frames");
    m.frame(later)
}

/// `view` over `behind` as it stands on the desktop, with the pointer on the part `pointed`.
fn shot(behind: &[u8], view: &BarViewState, pointed: Option<usize>, solid: bool) -> Shot {
    let b = Bench::new(W as u32, H as u32);
    let measure = |s: &str, face| b.kit.measure(s, face);
    let bar = steps::bar(view, &measure);
    let x = ((W as f32 - bar.w) / 2.0).round();
    let mut sheets = Vec::new();
    if let Some(panel) = panels::panel(view, &measure) {
        let at = (
            ((W as f32 - panel.w) / 2.0).round(),
            TOP - MENU_GAP - panel.h,
        );
        sheets.push((panel, at, MENU_SOLID));
    }
    sheets.push((bar, (x, TOP), 0.0));
    let picture = b.picture(behind);
    let first = b.picture(behind);
    let extras = Extras {
        levels: [0.2, 0.5, 0.8, 0.6, 0.9, 0.4, 0.3],
        picture: Some(first),
    };
    let mut made = Vec::new();
    for (sheet, (x, y), _) in &sheets {
        let area = Area::new(*x, *y, sheet.w, sheet.h);
        let (mut glass, mut shadow) = (Backdrop::default(), Shadow::default());
        let part = Rect::from_size(*x as i32, *y as i32, sheet.w as i32, sheet.h as i32);
        glass
            .prepare(&b.dc, &picture, part, 1.0, 0.0)
            .expect("blur");
        let shadow = shadow
            .get(&b.dc, &[(area, sheet.radius)], 1.0)
            .expect("shadow");
        made.push((glass, shadow, area));
    }
    b.draw(|dc| {
        let p = Painter::new(dc, &b.kit, 1.0, (0.0, 0.0));
        let all = Area::new(0.0, 0.0, W as f32, H as f32);
        p.picture(&picture, all, true);
        for ((sheet, at, level), (glass, shadow, area)) in sheets.iter().zip(&made) {
            p.picture(&shadow.0, shadow.1, true);
            let on_bar = sheet.h < 57.0 && at.1 == TOP;
            let part = pointed.filter(|_| on_bar).and_then(|i| sheet.parts.get(i));
            let f = rest(sheet, part.map(|p| p.area.centre()));
            if !solid {
                glass.draw(&p, *area, *area, sheet.radius);
            }
            let level = if solid { 1.0 } else { *level };
            p.plate(*area, sheet.radius, level);
            let light = (f.rim.1 .0 + at.0, f.rim.1 .1 + at.1);
            p.rim_light(*area, sheet.radius, light, f.rim.0);
            let inner = Painter::new(dc, &b.kit, 1.0, *at);
            inner.clipped(Area::new(0.0, 0.0, area.w, area.h), |p| {
                paint::sheet(p, sheet, 0.0, &f, &extras);
            });
            inner.end();
            if let Some(part) = part.filter(|p| !p.name.is_empty()) {
                let w = tip_width(&b.kit, &part.name, part.key);
                let x = at.0 + part.area.centre().0 - w / 2.0;
                let y = at.1 - TIP_GAP - TIP_H;
                p.tip(Area::new(x, y, w, TIP_H), &part.name, part.key);
            }
        }
        p.end();
    });
    Shot {
        px: b.pixels(),
        sheets: sheets.into_iter().map(|(s, at, _)| (s, at)).collect(),
    }
}

/// White, dark code lines and a busy photo-like picture.
fn backdrops() -> [(&'static str, Vec<u8>); 3] {
    let make = |f: &dyn Fn(i32, i32) -> [u8; 3]| -> Vec<u8> {
        (0..W * H)
            .flat_map(|i| {
                let [r, g, b] = f(i % W, i / W);
                [b, g, r, 255]
            })
            .collect()
    };
    let code = |x: i32, y: i32| {
        [if y % 20 < 11 && (x / 9) % 3 > 0 {
            212
        } else {
            30
        }; 3]
    };
    let photo = |x: i32, y: i32| match (x / 70 + y / 40) % 4 {
        0 => [250, 214, 120],
        1 => [40, 90, 160],
        2 => [235, 240, 250],
        _ => [120, 40, 60],
    };
    [
        ("white", make(&|_, _| [255; 3])),
        ("code", make(&code)),
        ("photo", make(&photo)),
    ]
}

/// The best contrast any pixel of `r` has against the most common colour in it: what the eye
/// takes as ink and ground.
fn inked(px: &[u8], r: Area) -> f32 {
    let at = |x: i32, y: i32| {
        let i = ((y * W + x) * 4) as usize;
        [px[i + 2], px[i + 1], px[i]]
    };
    let (x0, y0) = (r.x as i32, r.y as i32);
    let spots = (y0..y0 + r.h as i32).flat_map(|y| (x0..x0 + r.w as i32).map(move |x| (x, y)));
    let mut seen = std::collections::HashMap::new();
    let mut all = Vec::new();
    for (x, y) in spots {
        let c = at(x, y);
        *seen.entry(c.map(|v| v / 8)).or_insert(0u32) += 1;
        all.push(c);
    }
    let ground = seen.iter().max_by_key(|(_, n)| **n).expect("pixels").0;
    let ground = ground.map(|v| (f32::from(v) * 8.0 + 4.0) / 255.0);
    let best = |c: &[u8; 3]| contrast(c.map(|v| f32::from(v) / 255.0), ground);
    all.iter().map(best).fold(0.0, f32::max)
}

fn every_view() -> Vec<(&'static str, BarViewState)> {
    let mut live = in_phase(BarPhase::Recording);
    live.audio.mic = true;
    let mut paused = live.clone();
    (paused.paused, paused.mic_muted, paused.trash_armed) = (true, true, true);
    let mut draw = live.clone();
    draw.draw_on = true;
    let mut gif = in_phase(BarPhase::Recording);
    gif.format = snaprkaps_record::RecordFormat::Gif;
    gif.elapsed_ms = 42_000;
    let menu = |menu| BarViewState {
        menu: Some(menu),
        ..ready_view()
    };
    let devices = DeviceMenu {
        loopback: false,
        names: vec!["USB microphone".into(), "Headset".into()],
        selected: Some(0),
    };
    let mut low = ready_view();
    low.low_disk = true;
    vec![
        ("ready", ready_view()),
        ("low", low),
        ("video", menu(Menu::Video)),
        ("devices", menu(Menu::Devices(devices))),
        ("count", in_phase(BarPhase::Countdown)),
        ("live", live),
        ("paused", paused),
        ("draw", draw),
        ("gif", gif),
        ("saving", in_phase(BarPhase::Saving)),
        ("saved", saved_view()),
        ("failed", failed_view()),
    ]
}

#[test]
fn glass_contrast_names_of_buttons_read_over_every_backdrop() {
    for (name, behind) in backdrops() {
        let shot = shot(&behind, &ready_view(), Some(4), false);
        let (sheet, at) = &shot.sheets[0];
        let part = &sheet.parts[4];
        assert!(!part.name.is_empty());
        let x = at.0 + part.area.centre().0 - 30.0;
        let tip = Area::new(x, at.1 - TIP_GAP - TIP_H + 6.0, 60.0, TIP_H - 12.0);
        let got = inked(&shot.px, tip);
        assert!(got >= 4.5, "{name}: {got}");
    }
}

#[test]
fn glass_contrast_recording_bar_reads_over_every_backdrop() {
    for (name, behind) in backdrops() {
        for solid in [false, true] {
            for (step, view) in every_view() {
                let shot = shot(&behind, &view, None, solid);
                for (sheet, at) in &shot.sheets {
                    for part in &sheet.parts {
                        let need = match &part.what {
                            What::Grip | What::Picture | What::Colour { .. } => continue,
                            What::Button { words, .. } if words.is_empty() => 3.0,
                            What::Choice { icon: Some(_), .. } | What::Meter => 3.0,
                            _ => 4.5,
                        };
                        let a = part.area;
                        let line = |y: f32, h: f32| {
                            Area::new(a.x + at.0 + 4.0, a.y + at.1 + y, a.w - 8.0, h)
                        };
                        let what = &part.what;
                        let lines = match what {
                            What::Say { note, .. } if !note.is_empty() => {
                                vec![line(3.0, 17.0), line(21.0, 15.0)]
                            }
                            _ => vec![line(4.0, a.h - 8.0)],
                        };
                        for r in lines {
                            let got = inked(&shot.px, r);
                            assert!(
                                got >= need,
                                "{step} on {name}, solid {solid}: {got} {what:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn glass_solid_recording_bar_keeps_every_part_where_it_was() {
    let [(_, white), ..] = backdrops();
    let bright = |s: &Shot| -> Vec<usize> {
        let dot = |c: &[u8]| c.iter().all(|v| *v > 225);
        let rows = (TOP as usize + 8)..(TOP as usize + 48);
        let (bar, at) = s.sheets.last().expect("bar");
        let cols = (at.0 as usize + 60)..((at.0 + bar.w) as usize - 12);
        rows.flat_map(|y| cols.clone().map(move |x| y * W as usize + x))
            .filter(|i| dot(&s.px[i * 4..i * 4 + 4]))
            .collect()
    };
    for (step, view) in every_view() {
        let glass = bright(&shot(&white, &view, None, false));
        let solid = bright(&shot(&white, &view, None, true));
        assert!(glass.len() > 15, "{step}: {}", glass.len());
        assert_eq!(glass, solid, "{step}");
    }
}

#[test]
#[ignore = "writes pictures for a look beside the mock-up"]
fn preview() {
    let dir = std::path::PathBuf::from(std::env::var("SNAPR_PREVIEW").expect("SNAPR_PREVIEW"));
    for name in ["photo", "white", "code"] {
        let behind = std::fs::read(dir.join(format!("{name}.raw"))).expect("backdrop");
        for (step, view) in every_view() {
            let pointed = (step == "failed").then_some(1);
            let px = shot(&behind, &view, pointed, step == "low").px;
            std::fs::write(dir.join(format!("rec-{name}-{step}.raw")), px).expect("written");
        }
    }
}
