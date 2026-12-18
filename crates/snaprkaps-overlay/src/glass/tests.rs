use snaprkaps_core::glass::{self, rgba, BAR_H, BAR_RADIUS, SHADOW_ROOM};
use snaprkaps_core::glass_icon::Icon;
use snaprkaps_core::Rect;

use super::bench::Bench;
use super::*;

fn at(px: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * w + x) * 4) as usize;
    [px[i + 2], px[i + 1], px[i], px[i + 3]]
}

const W: u32 = 400;
const H: u32 = 240;

fn bar() -> Area {
    Area::new(80.0, 90.0, 240.0, BAR_H)
}

/// One empty plate over a flat colour.
fn plate_over(colour: u8, solid: f32) -> Vec<u8> {
    let b = Bench::new(W, H);
    let flat: Vec<u8> = [colour, colour, colour, 255].repeat((W * H) as usize);
    let behind = b.picture(&flat);
    let whole = Rect::from_size(0, 0, W as i32, H as i32);
    let mut back = Backdrop::default();
    back.prepare(&b.dc, &behind, whole, 1.0, 0.0).expect("blur");
    let (shadow, room) = Shadow::default()
        .get(&b.dc, &[(bar(), BAR_RADIUS)], 1.0)
        .expect("shadow");
    b.draw(|dc| {
        let p = Painter::new(dc, &b.kit, 1.0, (0.0, 0.0));
        p.picture(&behind, Area::new(0.0, 0.0, W as f32, H as f32), true);
        p.picture(&shadow, room, true);
        back.draw(&p, Area::default(), bar(), BAR_RADIUS);
        p.plate(bar(), BAR_RADIUS, solid);
        p.end();
    });
    b.pixels()
}

#[test]
fn glass_look_shadow_stays_outside_and_there_is_no_glow() {
    let px = plate_over(128, 0.0);
    let grey = |x, y| at(&px, W, x, y)[0];
    assert!(
        grey(200, 160) < 110,
        "dark below the bar: {}",
        grey(200, 160)
    );
    assert!(grey(200, 160) < grey(200, 80), "light comes from above");
    // Nothing around the plate is brighter than the picture was.
    for y in 0..H {
        for x in 0..W {
            let near = bar().inset(-1.0).contains((x as f32, y as f32));
            assert!(near || grey(x, y) <= 128, "glow at {x},{y}");
        }
    }
    assert_eq!(bar().inset(-SHADOW_ROOM).w, 240.0 + 2.0 * SHADOW_ROOM);
}

#[test]
fn glass_look_blur_darkens_as_the_mock_up_does() {
    let px = plate_over(255, 0.0);
    // The middle row: CSS gives white * .56 behind a 56 % tint of rgb(42 40 47).
    let want = 255.0 * 0.56 * 0.44 + 42.5 * 0.56;
    let got = f32::from(at(&px, W, 200, 118)[0]);
    assert!((got - want).abs() < 4.0, "{got} instead of {want}");
}

#[test]
fn glass_look_rim_is_brightest_at_the_top_left() {
    let px = plate_over(0, 0.0);
    let (top, bottom) = (at(&px, W, 115, 90)[0], at(&px, W, 200, 145)[0]);
    assert!(top > 110 && top > bottom, "{top} {bottom}");
}

#[test]
fn glass_solid_plate_hides_the_picture_and_keeps_its_shape() {
    let (white, black) = (plate_over(255, 1.0), plate_over(0, 1.0));
    for (x, y) in [(120, 100), (200, 118), (300, 135)] {
        assert_eq!(at(&white, W, x, y), at(&black, W, x, y));
    }
    let glassy = plate_over(255, 0.0);
    let edge = |px: &[u8]| (0..W).find(|&x| at(px, W, x, 118)[0] < 100);
    assert_eq!(edge(&white), edge(&glassy).or(edge(&white)));
}

#[test]
fn glass_look_every_icon_draws_something() {
    let b = Bench::new(40, 40);
    for icon in Icon::ALL {
        b.draw(|dc| {
            let p = Painter::new(dc, &b.kit, 1.0, (0.0, 0.0));
            let cell = Area::new(0.0, 0.0, 40.0, 40.0);
            p.icon(icon, cell, 20.0, rgba(glass::TEXT, 1.0));
            p.end();
        });
        let inked = b.pixels().chunks(4).filter(|p| p[3] > 100).count();
        assert!(inked > 10, "{icon:?}: {inked}");
    }
}

#[test]
fn glass_look_the_bear_is_in_the_grip() {
    let (side, px) =
        super::kit::logo_pixels(include_str!("../../../../assets/icon/snaprkaps-20.svg"));
    let yellow = px
        .chunks(4)
        .filter(|p| p[..3] == [0x3C, 0xC9, 0xFF])
        .count();
    assert_eq!(side, 20);
    assert!(yellow > 60, "{yellow}");
}

#[test]
fn glass_look_tip_is_wide_enough_for_its_key() {
    let b = Bench::new(8, 8);
    let plain = tip_width(&b.kit, "Region", "");
    assert!(tip_width(&b.kit, "Region", "1") > plain + 20.0);
}
