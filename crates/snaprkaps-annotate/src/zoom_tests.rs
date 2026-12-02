use super::*;

fn view(x: f32, y: f32, w: f32, h: f32) -> RectF {
    RectF {
        min: Pt::new(x, y),
        max: Pt::new(x + w, y + h),
    }
}

fn close(a: Pt, b: Pt) -> bool {
    (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01
}

#[test]
fn an_image_that_fits_opens_at_100_percent_on_whole_pixels() {
    let mut z = Zoom::new((801, 601));
    let v = view(0.0, 60.0, 1000.0, 700.0);
    z.layout(v);
    assert_eq!(z.scale, 1.0);
    assert_eq!(z.percent(), 100);
    let o = z.origin(v);
    assert_eq!((o.x.fract(), o.y.fract()), (0.0, 0.0));
    // One image pixel is one screen pixel.
    let a = z.to_screen(v, Pt::new(10.0, 10.0));
    let b = z.to_screen(v, Pt::new(11.0, 10.0));
    assert_eq!(b.x - a.x, 1.0);
}

#[test]
fn a_bigger_image_opens_fitted_and_follows_the_window() {
    let mut z = Zoom::new((3840, 2160));
    let v = view(0.0, 0.0, 1920.0, 1080.0);
    z.layout(v);
    assert_eq!(z.scale, 0.5);
    z.layout(view(0.0, 0.0, 960.0, 1080.0));
    assert_eq!(z.scale, 0.25);
}

#[test]
fn screen_and_image_points_round_trip_at_every_level() {
    let v = view(5.0, 48.0, 1280.0, 720.0);
    for level in LEVELS {
        let mut z = Zoom::new((1920, 1080));
        z.zoom_to(v, Pt::new(400.0, 300.0), level);
        for p in [
            Pt::new(0.0, 0.0),
            Pt::new(123.5, 77.25),
            Pt::new(1919.0, 1079.0),
        ] {
            let back = z.to_image(v, z.to_screen(v, p));
            assert!(close(back, p), "level {level}: {p:?} -> {back:?}");
        }
    }
}

#[test]
fn ctrl_wheel_keeps_the_point_under_the_pointer() {
    let v = view(0.0, 0.0, 1000.0, 800.0);
    let mut z = Zoom::new((4000, 3000));
    z.layout(v);
    let anchor = Pt::new(700.0, 250.0);
    let under = z.to_image(v, anchor);
    z.wheel(v, anchor, 3.0);
    // Rounding the origin to a whole pixel moves the point by under one screen pixel.
    let now = z.to_screen(v, under);
    assert!((now.x - anchor.x).abs() <= 0.5 && (now.y - anchor.y).abs() <= 0.5);
    assert!(!z.fit);
}

#[test]
fn zoom_is_clamped_and_stops_at_100_percent() {
    let v = view(0.0, 0.0, 800.0, 600.0);
    let mut z = Zoom::new((800, 600));
    z.layout(v);
    z.wheel(v, Pt::new(10.0, 10.0), 100.0);
    assert_eq!(z.scale, MAX);
    // Going down from 800%, passing 100% stops there; the next turn goes on.
    z.wheel(v, Pt::new(10.0, 10.0), -100.0);
    assert_eq!(z.scale, 1.0);
    z.wheel(v, Pt::new(10.0, 10.0), -100.0);
    assert_eq!(z.scale, MIN);
    // From 90%, one notch up (112.5%) stops at 100%.
    z.zoom_to(v, Pt::new(0.0, 0.0), 0.9);
    z.wheel(v, Pt::new(0.0, 0.0), 1.0);
    assert_eq!(z.scale, 1.0);
}

#[test]
fn steps_walk_the_levels_and_ctrl_0_ctrl_1_work() {
    let v = view(0.0, 0.0, 1000.0, 1000.0);
    let mut z = Zoom::new((500, 500));
    z.layout(v);
    z.step(v, true);
    assert_eq!(z.scale, 1.25);
    z.step(v, false);
    z.step(v, false);
    assert_eq!(z.scale, 0.75);
    z.actual(v);
    assert_eq!(z.scale, 1.0);
    z.zoom_to(v, Pt::new(0.0, 0.0), 4.0);
    z.fit(v);
    assert!(z.fit);
    assert_eq!(z.scale, 1.0, "fit never enlarges past 100%");
}

#[test]
fn panning_moves_with_the_drag_and_stays_inside_the_image() {
    let v = view(0.0, 0.0, 1000.0, 1000.0);
    let mut z = Zoom::new((4000, 4000));
    z.zoom_to(v, Pt::new(500.0, 500.0), 1.0);
    let before = z.to_screen(v, Pt::new(2000.0, 2000.0));
    z.pan(v, 30.0, -20.0);
    let after = z.to_screen(v, Pt::new(2000.0, 2000.0));
    assert!(close(after, Pt::new(before.x + 30.0, before.y - 20.0)));
    // Far past the edge: the image's corner stops at the viewport's corner.
    z.pan(v, 1.0e6, 1.0e6);
    assert!(close(z.origin(v), Pt::new(0.0, 0.0)));
}

#[test]
fn a_small_image_stays_centred_and_cannot_be_panned() {
    let v = view(0.0, 0.0, 1000.0, 1000.0);
    let mut z = Zoom::new((200, 100));
    z.layout(v);
    let o = z.origin(v);
    z.pan(v, 50.0, 50.0);
    assert_eq!(z.origin(v), o);
    assert!(z.fit, "a pan that moved nothing keeps fit");
    assert_eq!(o, Pt::new(400.0, 450.0));
}
