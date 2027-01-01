use super::*;

/// The share of a `w` x `h` picture that is inside the outline.
fn share(cut: Cut, w: u32, h: u32) -> f32 {
    let mut outside = 0.0;
    cut.for_each_outside(w, h, |_, _, c| outside += 1.0 - c);
    1.0 - outside / (w * h) as f32
}

#[test]
fn an_ellipse_covers_the_area_it_should() {
    let expected = std::f32::consts::FRAC_PI_4;
    for (w, h) in [(100, 100), (301, 99), (40, 400)] {
        let got = share(Cut::Ellipse, w, h);
        assert!((got - expected).abs() < 0.004, "{w}x{h}: {got}");
    }
}

#[test]
fn rounded_only_loses_its_corners() {
    assert_eq!(share(Cut::Rect, 100, 50), 1.0);
    let c = |x, y| Cut::Rounded.coverage(x, y, 200.0, 100.0);
    assert_eq!(c(0.5, 0.5), 0.0, "the corner is gone");
    assert_eq!(c(100.0, 0.5), 1.0, "the middle of an edge stays");
    assert_eq!(c(0.5, 50.0), 1.0);
    // Four corners of radius 12 lose (4 - pi) r^2.
    let lost = (1.0 - share(Cut::Rounded, 200, 100)) * 20_000.0;
    assert!((lost - 123.6).abs() < 4.0, "lost {lost}");
}

#[test]
fn every_outside_pixel_is_visited_once() {
    for (w, h) in [(1, 1), (2, 5), (7, 7), (30, 12)] {
        for cut in Cut::ALL {
            let mut seen = std::collections::HashSet::new();
            cut.for_each_outside(w, h, |x, y, c| {
                assert!(x < w && y < h && (0.0..1.0).contains(&c));
                assert!(seen.insert((x, y)), "{cut:?} {w}x{h} at {x},{y}");
            });
            for y in 0..h {
                for x in 0..w {
                    let c = cut.coverage(x as f32 + 0.5, y as f32 + 0.5, w as f32, h as f32);
                    assert_eq!(
                        seen.contains(&(x, y)),
                        c < 1.0,
                        "{cut:?} {w}x{h} at {x},{y}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_locked_size_follows_the_longer_side_and_stays_in_the_room() {
    let big = (5000.0, 5000.0);
    assert_eq!(Ratio::Free.fit(30.0, 90.0, big), (30.0, 90.0));
    assert_eq!(Ratio::Square.fit(30.0, 90.0, big), (90.0, 90.0));
    assert_eq!(Ratio::Wide.fit(160.0, 10.0, big), (160.0, 90.0));
    assert_eq!(Ratio::Wide.fit(10.0, 90.0, big), (160.0, 90.0));
    assert_eq!(
        Ratio::Square.fit(300.0, 90.0, (500.0, 100.0)),
        (100.0, 100.0)
    );
}

#[test]
fn shapes_go_round_and_a_circle_is_square() {
    let mut cut = Cut::default();
    for _ in 0..Cut::ALL.len() {
        cut = cut.next();
    }
    assert_eq!(cut, Cut::Rect);
    assert_eq!(Cut::Circle.ratio(Ratio::Wide), Ratio::Square);
    assert_eq!(Cut::Ellipse.ratio(Ratio::Wide), Ratio::Wide);
}
