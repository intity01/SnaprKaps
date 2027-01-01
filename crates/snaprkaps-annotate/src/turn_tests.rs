use super::*;
use crate::export::export;
use crate::shape::{Rgba, Style};

fn numbered(w: u32, h: u32) -> Image {
    let data = (0..w * h).flat_map(|i| [i as u8, (i >> 8) as u8, 7, 255]);
    Image::from_bgra(w, h, data.collect()).unwrap()
}

#[test]
fn quarter_turns_move_every_pixel_and_add_up() {
    let img = numbered(5, 3);
    let once = img.turned(1);
    assert_eq!((once.width, once.height), (3, 5));
    assert_eq!(
        once.pixel(2, 0),
        img.pixel(0, 0),
        "top left goes to top right"
    );
    assert_eq!(once.pixel(0, 0), img.pixel(0, 2));
    assert_eq!(once.turned(1), img.turned(2));
    assert_eq!(img.turned(2).turned(1), img.turned(3));
    assert_eq!(once.turned(3), img);
}

#[test]
fn shapes_turn_with_the_picture() {
    let base = Image::filled(60, 40, [200, 200, 200, 255]);
    let mut doc = Doc::new(60, 40);
    doc.shapes.push(Shape::Rect {
        rect: RectF::from_points(Pt::new(5.0, 8.0), Pt::new(25.0, 20.0)),
        style: Style {
            color: Rgba::RED,
            width: 4.0,
        },
    });
    doc.crop = Some(RectF::from_points(Pt::new(2.0, 3.0), Pt::new(50.0, 30.0)));
    let flat = export(&base, &doc, None);
    for q in 1..4 {
        let mut turned = doc.clone();
        turned.turn(q);
        assert_eq!(turned.turns, q);
        assert_eq!(
            export(&base.turned(q), &turned, None),
            flat.turned(q),
            "{q}"
        );
    }
}

#[test]
fn words_stay_on_the_same_spot_and_come_back() {
    let mut doc = Doc::new(300, 100);
    let text = Shape::Text {
        at: Pt::new(20.0, 30.0),
        text: "hello".into(),
        size: 20.0,
        color: Rgba::RED,
    };
    doc.shapes.push(text.clone());
    doc.turn(1);
    let b = doc.shapes[0].bounds();
    assert_eq!(b.width(), text.bounds().width(), "still upright");
    doc.turn(3);
    let Shape::Text { at, .. } = &doc.shapes[0] else {
        panic!()
    };
    assert!(at.dist(Pt::new(20.0, 30.0)) < 0.01);
}
