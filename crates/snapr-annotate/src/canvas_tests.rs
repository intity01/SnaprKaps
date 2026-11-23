use super::*;
use crate::doc::Doc;
use crate::export::render;
use crate::shape::{Pt, RectF, Rgba, Style};

fn style(width: f32) -> Style {
    Style {
        color: Rgba(255, 0, 0, 255),
        width,
    }
}

fn same_as_render(base: &Image, c: &Canvas, shapes: &[Shape]) {
    let mut doc = Doc::new(base.width, base.height);
    doc.shapes = shapes.to_vec();
    let want = render(base, &doc, None).to_rgba();
    let got = c.rgba(0, 0, c.width(), c.height());
    let bad: Vec<(usize, u8)> = got
        .iter()
        .zip(&want)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| (i / 4, a.abs_diff(*b)))
        .collect();
    if let Some(&(first, _)) = bad.first() {
        let worst = bad.iter().map(|b| b.1).max().unwrap_or(0);
        let w = c.width() as usize;
        panic!(
            "{} bytes differ, worst by {worst}, first at pixel ({}, {})",
            bad.len(),
            first % w,
            first / w
        );
    }
}

#[test]
fn adding_shapes_draws_only_them_and_matches_a_full_render() {
    let base = Image::filled(200, 120, [10, 20, 30, 255]);
    let mut shapes = Vec::new();
    let mut c = Canvas::new(&base, &shapes, None);
    shapes.push(Shape::Pen {
        points: vec![Pt::new(10.0, 10.0), Pt::new(60.0, 40.0)],
        style: style(4.0),
    });
    let d = c.update(&base, &shapes, None);
    let Dirty::Area { x, y, w, h } = d else {
        panic!("expected an area, got {d:?}");
    };
    assert!(
        x <= 8 && y <= 8 && x + w >= 62 && y + h >= 42 && w < 200,
        "{d:?}"
    );
    shapes.push(Shape::Arrow {
        from: Pt::new(100.0, 100.0),
        to: Pt::new(190.0, 20.0),
        style: style(2.0),
    });
    shapes.push(Shape::Blur {
        rect: RectF::from_points(Pt::new(0.0, 0.0), Pt::new(50.0, 50.0)),
    });
    assert!(matches!(c.update(&base, &shapes, None), Dirty::Area { .. }));
    same_as_render(&base, &c, &shapes);
    assert_eq!(c.update(&base, &shapes, None), Dirty::None);
}

/// A scene with every kind of shape that has pixels without fonts, at fractional positions.
fn scene() -> (Image, Vec<Shape>) {
    let data = (0..400u32 * 300)
        .flat_map(|i| {
            [
                (i % 251) as u8,
                (i / 7 % 241) as u8,
                (i % 13 * 19) as u8,
                255,
            ]
        })
        .collect();
    let base = Image::from_bgra(400, 300, data).expect("base");
    let shapes = vec![
        Shape::Blur {
            rect: RectF::from_points(Pt::new(150.3, 40.6), Pt::new(260.2, 120.7)),
        },
        Shape::Pen {
            points: vec![
                Pt::new(20.25, 30.5),
                Pt::new(120.75, 80.125),
                Pt::new(200.4, 60.6),
            ],
            style: style(4.0),
        },
        Shape::Highlight {
            points: vec![Pt::new(30.5, 200.5), Pt::new(220.3, 210.9)],
            style: Style {
                color: Rgba(255, 230, 0, 110),
                width: 14.0,
            },
        },
        Shape::Rect {
            rect: RectF::from_points(Pt::new(240.4, 150.6), Pt::new(330.1, 260.2)),
            style: style(3.0),
        },
        Shape::Arrow {
            from: Pt::new(300.7, 40.2),
            to: Pt::new(360.3, 120.9),
            style: style(5.0),
        },
        Shape::Pixelate {
            rect: RectF::from_points(Pt::new(60.0, 120.0), Pt::new(130.0, 170.0)),
        },
        Shape::Step {
            center: Pt::new(100.5, 250.5),
            number: 1,
            radius: 14.0,
            color: Rgba(0, 120, 255, 255),
        },
    ];
    (base, shapes)
}

fn area_of(d: Dirty) -> (u32, u32, u32, u32) {
    match d {
        Dirty::Area { x, y, w, h } => (x, y, w, h),
        other => panic!("expected an area, got {other:?}"),
    }
}

#[test]
fn moving_a_shape_under_others_renders_only_its_area() {
    let (base, mut shapes) = scene();
    let mut c = Canvas::new(&base, &shapes, None);
    for (i, (dx, dy)) in [(1, (7.3, 2.6)), (3, (-20.0, 11.5)), (4, (0.4, -0.3))] {
        shapes[i].translate(dx, dy);
        let (_, _, w, h) = area_of(c.update(&base, &shapes, None));
        assert!(w * h < 400 * 300 / 2, "shape {i}: {w}x{h}");
        same_as_render(&base, &c, &shapes);
    }
}

#[test]
fn an_effect_the_area_touches_is_rendered_whole() {
    let (base, mut shapes) = scene();
    let mut c = Canvas::new(&base, &shapes, None);
    // The pen runs under the blur's left edge; the whole blur must be redone.
    shapes[1].translate(3.0, 4.0);
    let (x, y, w, h) = area_of(c.update(&base, &shapes, None));
    assert!(
        x <= 150 && y <= 41 && x + w >= 260 && y + h >= 121,
        "{x} {y} {w} {h}"
    );
    same_as_render(&base, &c, &shapes);
}

#[test]
fn deleting_recolouring_and_undoing_match_a_full_render() {
    let (base, all) = scene();
    let mut c = Canvas::new(&base, &all, None);
    let mut fewer = all.clone();
    fewer.remove(4);
    area_of(c.update(&base, &fewer, None));
    same_as_render(&base, &c, &fewer);
    let mut recoloured = fewer.clone();
    if let Shape::Pen { style, .. } = &mut recoloured[1] {
        style.color = Rgba(0, 200, 0, 255);
    }
    area_of(c.update(&base, &recoloured, None));
    same_as_render(&base, &c, &recoloured);
    // Undo back to the full list: the arrow returns in the middle of nothing new.
    c.update(&base, &all, None);
    same_as_render(&base, &c, &all);
}

#[test]
fn a_change_covering_most_of_the_image_or_text_renders_everything() {
    let base = Image::filled(80, 60, [200, 200, 200, 255]);
    let pen = Shape::Pen {
        points: vec![Pt::new(5.0, 5.0), Pt::new(70.0, 50.0)],
        style: style(3.0),
    };
    let mut c = Canvas::new(&base, std::slice::from_ref(&pen), None);
    assert_eq!(c.update(&base, &[], None), Dirty::All);
    same_as_render(&base, &c, &[]);
    let text = Shape::Text {
        at: Pt::new(1.0, 1.0),
        text: "a".into(),
        size: 12.0,
        color: Rgba(0, 0, 0, 255),
    };
    assert_eq!(c.update(&base, &[text], None), Dirty::All);
}
