use crate::export::export;
use crate::formats::{encode, Format};
use crate::frame::{self, FrameSettings};
use crate::shape::{Pt, RectF};
use crate::{png, Cut, Doc, Image, Mask};

fn doc(cut: Cut, spotlight: bool) -> Doc {
    let mut doc = Doc::new(80, 60);
    doc.crop = Some(RectF::from_points(Pt::new(20.0, 10.0), Pt::new(60.0, 50.0)));
    doc.mask = Mask { cut, spotlight };
    doc
}

fn base() -> Image {
    Image::filled(80, 60, [40, 120, 200, 255])
}

#[test]
fn outside_a_circle_nothing_is_left() {
    let out = export(&base(), &doc(Cut::Circle, false), None);
    assert_eq!((out.width, out.height), (40, 40));
    assert_eq!(out.pixel(0, 0), [0, 0, 0, 0], "no hidden colour either");
    assert_eq!(out.pixel(20, 20), [40, 120, 200, 255]);
    let edge = (0..40).filter(|x| (1..255).contains(&out.pixel(*x, 5)[3]));
    assert!(edge.count() >= 2, "the edge is smooth");
}

#[test]
fn a_spotlight_keeps_the_size_and_darkens_around() {
    for cut in Cut::ALL {
        let out = export(&base(), &doc(cut, true), None);
        assert_eq!((out.width, out.height), (80, 60));
        assert!(out.is_opaque());
        assert_eq!(out.pixel(40, 30), [40, 120, 200, 255], "{cut:?}");
        assert_eq!(out.pixel(2, 2), [14, 43, 71, 255], "{cut:?}");
        assert_eq!(out.pixel(2, 30), [14, 43, 71, 255], "{cut:?}");
        let corner = out.pixel(20, 10);
        assert_eq!(corner == [40, 120, 200, 255], cut == Cut::Rect, "{cut:?}");
    }
}

#[test]
fn png_and_webp_keep_the_transparency() {
    let out = export(&base(), &doc(Cut::Ellipse, false), None);
    let (w, h, rgba) = png::decode_rgba(&png::encode(&out).unwrap()).unwrap();
    assert_eq!((w, h), (40, 40));
    assert_eq!(rgba, out.to_rgba_alpha());
    let webp = encode(&out, Format::Webp).unwrap();
    let back = image::load_from_memory(&webp).unwrap().to_rgba8();
    assert_eq!(back.get_pixel(0, 0).0[3], 0);
    assert_eq!(back.get_pixel(20, 20).0, [200, 120, 40, 255]);
}

#[test]
fn jpg_is_white_where_the_picture_was_cut() {
    let out = export(&base(), &doc(Cut::Ellipse, false), None);
    let jpg = image::load_from_memory(&encode(&out, Format::Jpg).unwrap()).unwrap();
    let corner = jpg.to_rgb8().get_pixel(0, 0).0;
    assert!(corner.iter().all(|c| *c > 245), "{corner:?}");
}

#[test]
fn a_frame_shows_its_background_around_the_shape() {
    let mut style = FrameSettings {
        enabled: true,
        ..FrameSettings::default()
    };
    let out = export(&base(), &doc(Cut::Circle, false), None);
    let at = frame::layout(40, 40, &style);
    let framed = frame::render(&out, &style, None);
    assert!(framed.is_opaque());
    let middle = framed.pixel(at.card_x + 20, at.card_y + at.bar + 20 - at.bar / 2);
    assert_eq!(middle, [40, 120, 200, 255]);
    style.shadow = 0.0;
    let plain = frame::render(&out, &style, None);
    let bare = frame::render(&Image::filled(40, 40, [0, 0, 0, 0]), &style, None);
    let corner = (at.card_x, at.card_y + at.bar / 2);
    assert_eq!(
        plain.pixel(corner.0, corner.1),
        bare.pixel(corner.0, corner.1)
    );
    assert_ne!(
        framed.pixel(corner.0, corner.1),
        plain.pixel(corner.0, corner.1)
    );
}
