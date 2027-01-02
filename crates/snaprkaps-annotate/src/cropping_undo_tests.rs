//! The ratio the crop is held to follows undo, redo and "Remove crop".

use super::*;

#[test]
fn undo_and_redo_bring_the_ratio_back() {
    let mut ed = Editor::new(400, 200);
    ed.set_ratio(Ratio::Wide);
    assert!(ed.undo());
    assert_eq!((ed.ratio, ed.doc.crop), (Ratio::Free, None));
    assert!(ed.redo());
    assert_eq!(ed.ratio, Ratio::Wide);
    assert!(ed.doc.crop.is_some());
}

#[test]
fn undoing_a_turn_holds_the_wide_crop_again() {
    let mut ed = Editor::new(400, 200);
    ed.set_ratio(Ratio::Wide);
    ed.turn(true);
    assert_eq!(ed.ratio, Ratio::Free);
    assert!(ed.undo());
    assert_eq!(ed.ratio, Ratio::Wide);
}

#[test]
fn a_circle_undone_leaves_no_hidden_ratio() {
    let mut ed = Editor::new(400, 200);
    ed.set_cut(Cut::Circle);
    ed.set_ratio(Ratio::Wide);
    assert!(ed.undo());
    assert_eq!((ed.doc.mask.cut, ed.ratio), (Cut::Circle, Ratio::Free));
}

#[test]
fn removing_the_crop_lets_go_of_the_ratio() {
    let mut ed = Editor::new(400, 200);
    ed.set_ratio(Ratio::Square);
    ed.clear_crop();
    assert_eq!((ed.crop_ratio(), ed.doc.crop), (Ratio::Free, None));
    assert!(ed.undo());
    assert_eq!(ed.ratio, Ratio::Square);
}
