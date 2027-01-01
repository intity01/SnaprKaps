//! A selection with a shape: inside it the screen is bright, outside it is dimmed.
//! `SNAPR_SHOT_DIR=<folder> cargo test -p snaprkaps-overlay shape` also writes the pictures
//! (1400x860 BGRA).

use snaprkaps_core::bar::{BarAction, BarIcon, BarItem};
use snaprkaps_core::{Cut, Ratio, Rect};
use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;

use crate::bar_preview_tests::{at, backdrops, drawn, layout_with, toggle};
use crate::glass::bench::Bench;
use crate::labels::Labels;
use crate::render_init::{paint_dim_and_viewfinder, LastSelection, DIM_MAX_ALPHA};
use crate::sel_anim::RectF;
use crate::viewfinder::ViewfinderBrushes;

const FULL: (i32, i32) = (1400, 860);

fn save(name: &str, px: &[u8]) {
    let Ok(dir) = std::env::var("SNAPR_SHOT_DIR") else {
        return;
    };
    std::fs::write(format!("{dir}/{name}.raw"), px).expect("written");
}

fn selected(behind: &[u8], rect: Rect, cut: Cut) -> Vec<u8> {
    let b = Bench::new(FULL.0 as u32, FULL.1 as u32);
    let picture = b.picture(behind);
    let brushes = ViewfinderBrushes::new(&b.dc).expect("brushes");
    let mut labels = Labels::new().expect("labels");
    let black = D2D1_COLOR_F {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: DIM_MAX_ALPHA,
    };
    // SAFETY: a brush on the bench's own live context.
    let dim = unsafe { b.dc.CreateSolidColorBrush(&black, None) }.expect("brush");
    let sel = LastSelection {
        rect: RectF::from_rect(rect),
        exact: rect,
        dragging: true,
        label: format!("{} × {}", rect.width(), rect.height()),
        dpi: 96,
        whole_screen: false,
        cut,
    };
    b.draw(|dc| {
        let p = crate::glass::Painter::new(dc, &b.kit, 1.0, (0.0, 0.0));
        let all = crate::glass::Area::new(0.0, 0.0, FULL.0 as f32, FULL.1 as f32);
        p.picture(&picture, all, true);
        p.end();
        let full = Rect::from_size(0, 0, FULL.0, FULL.1);
        // SAFETY: the bench has the drawing block open.
        unsafe {
            paint_dim_and_viewfinder(dc, &dim, &mut labels, &brushes, full, 1.0, Some(&sel));
        }
    });
    b.pixels()
}

#[test]
fn shape_only_the_shape_stays_bright() {
    let [(_, white), .., (_, photo)] = backdrops();
    let rect = Rect::from_size(400, 200, 600, 400);
    for cut in Cut::ALL {
        let rect = if cut == Cut::Circle {
            Rect::from_size(400, 200, 400, 400)
        } else {
            rect
        };
        let px = selected(&white, rect, cut);
        // Clear of the outline and its corner marks, every pixel follows the cut itself.
        let (w, h) = (rect.width() as f32, rect.height() as f32);
        let mut seen = [0usize; 2];
        for y in (0..rect.height()).step_by(7) {
            for x in (0..rect.width()).step_by(7) {
                let near = [(-5, 0), (5, 0), (0, -5), (0, 5)].map(|(dx, dy)| {
                    let (cx, cy) = ((x + dx) as f32, (y + dy) as f32);
                    cut.coverage(cx, cy, w, h) > 0.5
                });
                let edge = x.min(y).min(rect.width() - x).min(rect.height() - y) < 6;
                if edge || near.iter().any(|n| *n != near[0]) {
                    continue;
                }
                let light = at(&px, rect.left + x, rect.top + y)[0];
                assert_eq!(light > 0.9, near[0], "{cut:?} at {x},{y}: {light}");
                seen[usize::from(near[0])] += 1;
            }
        }
        assert!(seen[1] > 500, "{cut:?} {seen:?}");
        assert_eq!(seen[0] > 0, cut != Cut::Rect, "{cut:?} {seen:?}");
        assert!(at(&px, 100, 100)[0] < 0.5, "{cut:?}: the rest is dimmed");
        save(&format!("overlay-{cut:?}"), &selected(&photo, rect, cut));
    }
}

#[test]
fn shape_buttons_keep_their_place_and_look_different() {
    let [(_, white), ..] = backdrops();
    let item = |icon, id, active| BarItem {
        id,
        action: BarAction::Custom(id),
        ..toggle(icon, active)
    };
    let mut seen: Vec<(Rect, Vec<u8>)> = Vec::new();
    for (cut, ratio) in [
        (Cut::Rect, Ratio::Free),
        (Cut::Rounded, Ratio::Square),
        (Cut::Ellipse, Ratio::Wide),
        (Cut::Circle, Ratio::Square),
    ] {
        let extra = [
            item(BarIcon::Shape(cut), 802, cut != Cut::Rect),
            item(BarIcon::Ratio(ratio), 803, ratio != Ratio::Free),
        ];
        let l = layout_with(96, false, &extra);
        let cell = |id| l.items.iter().find(|(it, _)| it.id == id).expect("there").1;
        let px = drawn(&white, &l, None, false);
        save(&format!("bar-{cut:?}"), &px);
        assert!(seen.iter().all(|(at, _)| *at == cell(802)), "moved");
        assert!(seen.iter().all(|(_, before)| *before != px), "{cut:?}");
        seen.push((cell(802), px));
    }
}
