use super::*;
use crate::kind::Tool;

fn editor() -> Editor {
    let mut ed = Editor::new(400, 200);
    ed.tool = Tool::Crop;
    ed
}

fn drag(ed: &mut Editor, from: (f32, f32), to: (f32, f32)) {
    ed.press(Pt::new(from.0, from.1), false);
    ed.drag_to(Pt::new(to.0, to.1));
    ed.release(Pt::new(to.0, to.1));
}

#[test]
fn a_locked_crop_keeps_its_ratio_in_every_direction() {
    for to in [(380.0, 150.0), (20.0, 30.0), (380.0, 5.0), (10.0, 190.0)] {
        for (ratio, r) in [(Ratio::Square, 1.0), (Ratio::Wide, 16.0 / 9.0)] {
            let mut ed = editor();
            ed.ratio = ratio;
            drag(&mut ed, (200.4, 100.6), to);
            let (_, _, w, h) = ed.doc.output_rect();
            assert!(
                (w as f32 / r - h as f32).abs() < 1.0,
                "{ratio:?} {to:?}: {w}x{h}"
            );
            assert!(w > 50, "{ratio:?} {to:?}: {w}x{h}");
        }
    }
}

#[test]
fn handles_keep_the_ratio_and_the_picture_edge() {
    for (handle, to) in [
        ((200.0, 100.0), (900.0, 900.0)),
        ((200.0, 60.0), (330.0, 60.0)),
        ((150.0, 100.0), (150.0, 160.0)),
        ((100.0, 20.0), (-50.0, -50.0)),
        ((100.0, 60.0), (30.0, 60.0)),
    ] {
        let mut ed = editor();
        ed.doc.crop = Some(RectF::from_points(
            Pt::new(100.0, 20.0),
            Pt::new(200.0, 100.0),
        ));
        ed.ratio = Ratio::Square;
        drag(&mut ed, handle, to);
        let c = ed.doc.crop.unwrap();
        assert_eq!(c.width(), c.height(), "{handle:?}");
        assert!(c.min.x >= 0.0 && c.min.y >= 0.0 && c.max.x <= 400.0 && c.max.y <= 200.0);
        assert!(ed.history.undo(&mut ed.doc), "one step");
        assert!(!ed.history.can_undo());
    }
}

#[test]
fn a_circle_squares_the_crop_and_another_ratio_makes_it_an_ellipse() {
    let mut ed = editor();
    ed.set_cut(Cut::Circle);
    assert_eq!(ed.doc.output_rect(), (100, 0, 200, 200));
    assert_eq!(ed.crop_ratio(), Ratio::Square);
    ed.set_ratio(Ratio::Wide);
    assert_eq!(ed.doc.mask.cut, Cut::Ellipse);
    ed.undo();
    assert_eq!(ed.doc.mask.cut, Cut::Circle);
    ed.undo();
    assert_eq!(ed.doc.crop, None);
    assert_eq!(ed.doc.mask, crate::Mask::default());
}

#[test]
fn a_spotlight_starts_in_the_middle_and_keeps_the_whole_picture() {
    let mut ed = editor();
    ed.set_spotlight(true);
    assert_eq!(ed.doc.focus_rect(), (100, 50, 200, 100));
    assert_eq!(ed.doc.output_rect(), (0, 0, 400, 200));
    ed.clear_crop();
    assert_eq!((ed.doc.crop, ed.doc.mask), (None, crate::Mask::default()));
}

#[test]
fn a_turn_is_one_undo_step() {
    let mut ed = editor();
    let before = ed.doc.clone();
    ed.turn(false);
    assert_eq!((ed.doc.width, ed.doc.height, ed.doc.turns), (200, 400, 3));
    ed.undo();
    assert_eq!(ed.doc, before);
    ed.redo();
    ed.turn(true);
    assert_eq!(ed.doc, before);
}

#[test]
fn letting_go_of_a_ratio_adds_no_empty_undo_step() {
    let mut ed = editor();
    ed.set_ratio(Ratio::Wide);
    let held = ed.doc.clone();
    ed.set_ratio(Ratio::Free);
    assert_eq!((ed.crop_ratio(), &ed.doc), (Ratio::Free, &held));
    assert!(ed.history.undo(&mut ed.doc));
    assert_eq!(ed.doc.crop, None, "the first undo takes the crop back");
}
