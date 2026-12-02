use super::*;

fn style(w: f32) -> Style {
    Style {
        color: Rgba::RED,
        width: w,
    }
}

#[test]
fn rect_from_points_is_normalised() {
    let r = RectF::from_points(Pt::new(10.0, 5.0), Pt::new(2.0, 8.0));
    assert_eq!(r.min, Pt::new(2.0, 5.0));
    assert_eq!(r.max, Pt::new(10.0, 8.0));
    assert!(!r.is_empty());
    assert!(RectF::from_points(Pt::new(1.0, 1.0), Pt::new(1.5, 9.0)).is_empty());
}

#[test]
fn to_pixels_clamps_to_the_image() {
    let r = RectF::from_points(Pt::new(-5.0, 2.4), Pt::new(30.0, 7.6));
    assert_eq!(r.to_pixels(20, 10), Some((0, 2, 20, 6)));
    let outside = RectF::from_points(Pt::new(25.0, 0.0), Pt::new(30.0, 5.0));
    assert_eq!(outside.to_pixels(20, 10), None);
}

#[test]
fn arrow_hit_follows_the_line() {
    let a = Shape::Arrow {
        from: Pt::new(0.0, 0.0),
        to: Pt::new(100.0, 0.0),
        style: style(4.0),
    };
    assert!(a.hit(Pt::new(50.0, 3.0), 2.0));
    assert!(!a.hit(Pt::new(50.0, 10.0), 2.0));
    assert!(!a.hit(Pt::new(110.0, 0.0), 2.0));
}

#[test]
fn rectangle_is_hit_on_its_outline_only() {
    let r = Shape::Rect {
        rect: RectF::from_points(Pt::new(0.0, 0.0), Pt::new(100.0, 50.0)),
        style: style(2.0),
    };
    assert!(r.hit(Pt::new(0.0, 25.0), 2.0));
    assert!(r.hit(Pt::new(50.0, 51.0), 2.0));
    assert!(!r.hit(Pt::new(50.0, 25.0), 2.0));
}

#[test]
fn pen_hit_checks_every_segment() {
    let p = Shape::Pen {
        points: vec![Pt::new(0.0, 0.0), Pt::new(10.0, 0.0), Pt::new(10.0, 10.0)],
        style: style(2.0),
    };
    assert!(p.hit(Pt::new(11.0, 5.0), 1.0));
    assert!(!p.hit(Pt::new(5.0, 5.0), 1.0));
}

#[test]
fn translate_moves_every_point() {
    let mut p = Shape::Pen {
        points: vec![Pt::new(0.0, 0.0), Pt::new(1.0, 1.0)],
        style: style(1.0),
    };
    p.translate(5.0, -2.0);
    assert_eq!(
        p,
        Shape::Pen {
            points: vec![Pt::new(5.0, -2.0), Pt::new(6.0, -1.0)],
            style: style(1.0),
        }
    );
    let mut s = Shape::Step {
        center: Pt::new(1.0, 1.0),
        number: 1,
        radius: 10.0,
        color: Rgba::RED,
    };
    s.translate(1.0, 1.0);
    assert!(s.hit(Pt::new(2.0, 2.0), 0.0));
}

#[test]
fn highlighter_keeps_its_transparency_when_recoloured() {
    let mut h = Shape::Highlight {
        points: vec![Pt::new(0.0, 0.0)],
        style: Style {
            color: Rgba(255, 230, 0, 110),
            width: 16.0,
        },
    };
    h.set_color(Rgba(0, 200, 0, 255));
    assert_eq!(h.color(), Some(Rgba(0, 200, 0, 110)));
    let mut b = Shape::Blur {
        rect: RectF::default(),
    };
    b.set_color(Rgba::WHITE);
    assert_eq!(b.color(), None);
}

#[test]
fn width_scales_text_and_steps() {
    let mut t = Shape::Text {
        at: Pt::default(),
        text: "a".into(),
        size: 18.0,
        color: Rgba::RED,
    };
    t.set_width(5.0);
    assert!(matches!(t, Shape::Text { size, .. } if size == 30.0));
}
