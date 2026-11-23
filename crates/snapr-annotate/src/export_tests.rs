use super::*;
use crate::shape::RectF;

const GREY: [u8; 4] = [128, 128, 128, 255];

fn style(color: Rgba, width: f32) -> Style {
    Style { color, width }
}

/// Pixel as RGB, for readable asserts.
fn rgb(img: &Image, x: u32, y: u32) -> (u8, u8, u8) {
    let p = img.pixel(x, y);
    (p[2], p[1], p[0])
}

#[test]
fn empty_doc_exports_the_capture_unchanged() {
    let base = Image::filled(20, 10, [1, 2, 3, 255]);
    let out = export(&base, &Doc::new(20, 10), None);
    assert_eq!(out, base);
}

#[test]
fn rect_draws_its_outline_only() {
    let base = Image::filled(40, 40, GREY);
    let mut doc = Doc::new(40, 40);
    doc.shapes.push(Shape::Rect {
        rect: RectF::from_points(Pt::new(10.0, 10.0), Pt::new(30.0, 30.0)),
        style: style(Rgba(255, 0, 0, 255), 4.0),
    });
    let out = export(&base, &doc, None);
    assert_eq!(rgb(&out, 10, 20), (255, 0, 0));
    assert_eq!(rgb(&out, 20, 20), (128, 128, 128));
    assert_eq!(rgb(&out, 2, 2), (128, 128, 128));
}

#[test]
fn arrow_line_and_head_are_drawn() {
    let base = Image::filled(100, 40, [255, 255, 255, 255]);
    let mut doc = Doc::new(100, 40);
    doc.shapes.push(Shape::Arrow {
        from: Pt::new(10.0, 20.0),
        to: Pt::new(90.0, 20.0),
        style: style(Rgba(0, 0, 255, 255), 4.0),
    });
    let out = export(&base, &doc, None);
    assert_eq!(rgb(&out, 40, 20), (0, 0, 255), "shaft");
    assert_eq!(
        rgb(&out, 79, 24),
        (0, 0, 255),
        "head is wider than the shaft"
    );
    assert_eq!(rgb(&out, 40, 25), (255, 255, 255), "shaft stays thin");
}

#[test]
fn highlighter_is_translucent_and_does_not_darken_where_it_crosses_itself() {
    let base = Image::filled(60, 60, [255, 255, 255, 255]);
    let mut doc = Doc::new(60, 60);
    let pts = vec![
        Pt::new(5.0, 30.0),
        Pt::new(55.0, 30.0),
        Pt::new(30.0, 5.0),
        Pt::new(30.0, 55.0),
    ];
    doc.shapes.push(Shape::Highlight {
        points: pts,
        style: style(Rgba(255, 230, 0, 102), 12.0),
    });
    let out = export(&base, &doc, None);
    let single = rgb(&out, 10, 30);
    assert_eq!(single.0, 255);
    assert!((145..=160).contains(&single.2), "blue {}", single.2);
    assert_eq!(rgb(&out, 30, 30), single, "crossing point is not doubled");
}

#[test]
fn pixelate_hides_what_was_drawn_before_it() {
    let base = Image::filled(50, 50, GREY);
    let mut doc = Doc::new(50, 50);
    doc.shapes.push(Shape::Pen {
        points: vec![Pt::new(12.0, 12.0), Pt::new(13.0, 12.0)],
        style: style(Rgba(0, 0, 0, 255), 2.0),
    });
    doc.shapes.push(Shape::Pixelate {
        rect: RectF::from_points(Pt::new(10.0, 10.0), Pt::new(30.0, 30.0)),
    });
    let out = export(&base, &doc, None);
    let block = out.pixel(10, 10);
    for y in 10..20 {
        for x in 10..20 {
            assert_eq!(out.pixel(x, y), block);
        }
    }
    assert_eq!(rgb(&out, 40, 40), (128, 128, 128));
}

#[test]
fn crop_cuts_the_rendered_picture() {
    let mut base = Image::filled(30, 20, GREY);
    let i = (5 * 30 + 12) * 4;
    base.data[i..i + 4].copy_from_slice(&[0, 0, 255, 255]);
    let mut doc = Doc::new(30, 20);
    doc.crop = Some(RectF::from_points(Pt::new(10.0, 4.0), Pt::new(20.0, 9.0)));
    let out = export(&base, &doc, None);
    assert_eq!((out.width, out.height), (10, 5));
    assert_eq!(rgb(&out, 2, 1), (255, 0, 0));
    assert_eq!(
        render(&base, &doc, None).width,
        30,
        "render ignores the crop"
    );
}

#[test]
fn text_and_step_numbers_use_the_fonts() {
    let Some(fonts) = Fonts::system() else { return };
    let base = Image::filled(120, 60, [255, 255, 255, 255]);
    let mut doc = Doc::new(120, 60);
    doc.shapes.push(Shape::Text {
        at: Pt::new(4.0, 4.0),
        text: "Hi สวัสดี".into(),
        size: 24.0,
        color: Rgba(0, 0, 0, 255),
    });
    doc.shapes.push(Shape::Step {
        center: Pt::new(100.0, 40.0),
        number: 7,
        radius: 20.0,
        color: Rgba::RED,
    });
    let out = export(&base, &doc, Some(&fonts));
    let dark = (0..60)
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .filter(|&(x, y)| rgb(&out, x, y).0 < 60)
        .count();
    assert!(dark > 40, "text drew {dark} dark pixels");
    let inside = |x: u32, y: u32| Pt::new(x as f32, y as f32).dist(Pt::new(100.0, 40.0)) < 14.0;
    let white_in_badge = (28..52)
        .flat_map(|y| (88..112).map(move |x| (x, y)))
        .filter(|&(x, y)| inside(x, y) && rgb(&out, x, y).1 > 150)
        .count();
    let without = export(&base, &doc, None);
    assert!(white_in_badge > 5, "number drawn in white on the red disc");
    assert_eq!(
        rgb(&without, 100, 40).0,
        255,
        "disc still drawn without fonts"
    );
}
