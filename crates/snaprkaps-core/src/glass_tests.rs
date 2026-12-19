use super::*;

#[test]
fn glass_look_sizes_fit_together() {
    assert_eq!(BAR_H, BUTTON + PAD * 2.0);
    assert_eq!(BAR_RADIUS, BAR_H / 2.0);
}

#[test]
fn glass_look_plate_is_lit_on_top_and_shaded_below() {
    let stops = plate_stops(BAR_H, 0.0);
    assert!(stops.windows(2).all(|w| w[0].0 < w[1].0), "stops in order");
    let (first, middle, last) = (stops[0].1, stops[14].1, stops[28].1);
    assert!(first[0] > middle[0] && last[0] < middle[0]);
    assert!(stops.iter().all(|(_, c)| c[3] > 0.45 && c[3] < 0.9));
}

#[test]
fn glass_solid_plate_lets_nothing_through() {
    for (_, c) in plate_stops(BAR_H, 1.0) {
        assert!((c[3] - 1.0).abs() < 1e-5, "{c:?}");
    }
}

/// Lowest contrast of `text` on a plate between rows `from` and `to` (px of 56), over `behind`.
fn lowest(text: Rgb, behind: [f32; 3], (from, to): (f32, f32), solid: f32, veil: f32) -> f32 {
    let [r, g, b, _] = rgba(text, 1.0);
    let seen = tone(behind);
    plate_stops(BAR_H, solid)
        .into_iter()
        .filter(|(t, _)| (from..=to).contains(&(t * BAR_H)))
        .map(|(_, fill)| {
            let u = over(fill, [seen[0], seen[1], seen[2], 1.0]);
            let u = over([0.0, 0.0, 0.0, veil], u);
            contrast([r, g, b], [u[0], u[1], u[2]])
        })
        .fold(f32::MAX, f32::min)
}

#[test]
fn glass_contrast_holds_for_any_flat_backdrop() {
    for i in 0..27 {
        let c = [i % 3, i / 3 % 3, i / 9].map(|v| v as f32 / 2.0);
        let main = lowest(TEXT, c, (12.0, 44.0), 0.0, 0.0);
        assert!(main >= 4.5, "main text on {c:?}: {main}");
    }
    for grey in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let c = [grey; 3];
        let note = lowest(NOTE, c, (26.0, 46.0), 0.0, 0.0);
        let choice = lowest(TEXT_2, c, (12.0, 44.0), 0.0, GROOVE);
        let menu = lowest(ACCENT, c, (8.0, 48.0), MENU_SOLID, 0.0);
        let off = lowest(OFF, c, (18.0, 38.0), 0.0, 0.0);
        assert!(note >= 4.5 && choice >= 4.5, "{grey}: {note} {choice}");
        assert!(menu >= 4.5 && off >= 3.0, "{grey}: {menu} {off}");
    }
}

#[test]
fn glass_look_rim_light_comes_from_the_top_left() {
    let ((x0, y0), (x1, y1)) = gradient_line(660.0, 56.0, 160.0);
    assert!(x0 < x1 && y0 < y1);
    assert!((x0 + x1 - 660.0).abs() < 1e-3 && (y0 + y1 - 56.0).abs() < 1e-3);
}

#[test]
fn glass_look_falloff_matches_a_blurred_edge() {
    assert!((falloff(0.0, 7.0) - 0.5).abs() < 1e-4);
    assert!((falloff(7.0, 7.0) - 0.1587).abs() < 1e-3);
    assert!((falloff(-7.0, 7.0) - 0.8413).abs() < 1e-3);
}

#[test]
fn glass_motion_spring_overshoots_once_and_settles() {
    assert_eq!((spring(-1.0), spring(0.0)), (0.0, 0.0));
    assert_eq!((spring(1.0), spring(2.0)), (1.0, 1.0));
    let top = (0..=100)
        .map(|i| spring(i as f32 / 100.0))
        .fold(0.0, f32::max);
    assert!(top > 1.1 && top < 1.2, "{top}");
    assert!((spring(0.9) - 1.0).abs() < 0.005);
}
