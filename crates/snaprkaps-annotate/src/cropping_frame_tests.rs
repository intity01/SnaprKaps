//! A shape without a crop, as a shaped capture opens in the editor.

use super::*;
use crate::kind::Tool;

#[test]
fn a_shape_without_a_crop_is_resized_from_the_edge_of_the_picture() {
    let mut ed = Editor::new(400, 200);
    ed.tool = Tool::Crop;
    assert!(ed.handles().is_empty(), "nothing is cut yet");
    ed.doc.mask.cut = Cut::Ellipse;
    assert!(!ed.handles().is_empty());
    ed.press(Pt::new(400.0, 200.0), false);
    ed.release(Pt::new(300.0, 150.0));
    let kept = RectF::from_points(Pt::new(0.0, 0.0), Pt::new(300.0, 150.0));
    assert_eq!(ed.doc.crop, Some(kept));
    assert!(ed.undo());
    assert_eq!((ed.doc.crop, ed.doc.mask.cut), (None, Cut::Ellipse));
}

#[test]
fn a_press_on_a_handle_that_does_not_move_adds_no_crop() {
    let mut ed = Editor::new(400, 200);
    ed.tool = Tool::Crop;
    ed.doc.mask.cut = Cut::Rounded;
    ed.press(Pt::new(400.0, 200.0), false);
    ed.release(Pt::new(400.0, 200.0));
    assert!(!ed.history.can_undo(), "nothing to undo");
    assert_eq!(ed.doc.crop, None);
}
