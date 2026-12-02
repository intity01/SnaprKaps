use super::*;
use crate::handles::Handle;

fn pt(x: f32, y: f32) -> Pt {
    Pt::new(x, y)
}

fn drag(ed: &mut Editor, from: Pt, to: Pt) -> Option<Gesture> {
    let g = ed.press(from, false);
    ed.drag_to(Pt::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0));
    ed.release(to);
    g
}

#[test]
fn every_tool_has_a_unique_key() {
    for t in Tool::ALL {
        assert_eq!(Tool::from_key(t.key()), Some(t));
        assert_eq!(Tool::from_key(t.key().to_ascii_lowercase()), Some(t));
    }
    assert_eq!(Tool::from_key('Z'), None);
}

#[test]
fn drawing_a_rect_keeps_the_start_corner_and_selects_it() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Rect;
    ed.press(pt(50.0, 50.0), false);
    ed.drag_to(pt(70.0, 60.0));
    assert!(matches!(ed.preview(), Some(Shape::Rect { .. })));
    ed.drag_to(pt(30.0, 20.0));
    ed.release(pt(30.0, 20.0));
    assert_eq!(ed.preview(), None);
    let Shape::Rect { rect, .. } = &ed.doc.shapes[0] else {
        panic!("not a rect")
    };
    assert_eq!((rect.min, rect.max), (pt(30.0, 20.0), pt(50.0, 50.0)));
    assert_eq!(ed.selected, Some(0));
}

#[test]
fn a_click_without_a_drag_draws_no_arrow_but_a_pen_dot_stays() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Arrow;
    drag(&mut ed, pt(10.0, 10.0), pt(11.0, 10.0));
    assert!(ed.doc.shapes.is_empty());
    ed.tool = Tool::Pen;
    drag(&mut ed, pt(10.0, 10.0), pt(10.0, 10.0));
    assert_eq!(ed.doc.shapes.len(), 1);
}

#[test]
fn highlighter_is_translucent_and_wide() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Highlight;
    drag(&mut ed, pt(10.0, 10.0), pt(60.0, 10.0));
    let Shape::Highlight { style, points } = &ed.doc.shapes[0] else {
        panic!()
    };
    assert_eq!(style.color.3, 102);
    assert!(style.width >= 12.0);
    assert!(points.len() >= 2);
}

#[test]
fn steps_number_themselves() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Step;
    for x in [10.0, 40.0, 70.0] {
        ed.press(pt(x, 50.0), false);
        ed.release(pt(x, 50.0));
        ed.selected = None;
    }
    let numbers: Vec<u32> = ed
        .doc
        .shapes
        .iter()
        .map(|s| match s {
            Shape::Step { number, .. } => *number,
            _ => 0,
        })
        .collect();
    assert_eq!(numbers, [1, 2, 3]);
}

#[test]
fn moving_a_shape_is_one_undo_step() {
    let mut ed = Editor::new(200, 200);
    ed.tool = Tool::Arrow;
    drag(&mut ed, pt(10.0, 10.0), pt(100.0, 10.0));
    ed.tool = Tool::Select;
    ed.press(pt(50.0, 10.0), false);
    for x in 1..=20 {
        ed.drag_to(pt(50.0 + x as f32, 10.0 + x as f32));
    }
    ed.release(pt(70.0, 30.0));
    let Shape::Arrow { from, .. } = ed.doc.shapes[0] else {
        panic!()
    };
    assert_eq!(from, pt(30.0, 30.0));
    assert!(ed.undo());
    let Shape::Arrow { from, .. } = ed.doc.shapes[0] else {
        panic!()
    };
    assert_eq!(from, pt(10.0, 10.0));
    assert!(ed.undo());
    assert!(ed.doc.shapes.is_empty());
    assert!(ed.redo() && ed.redo());
    assert_eq!(ed.doc.shapes.len(), 1);
}

#[test]
fn a_press_that_does_not_move_records_nothing() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Rect;
    drag(&mut ed, pt(10.0, 10.0), pt(50.0, 50.0));
    let rev = ed.revision;
    ed.press(pt(10.0, 30.0), false);
    ed.release(pt(10.0, 30.0));
    assert_eq!(ed.revision, rev);
    assert!(ed.undo());
    assert!(!ed.undo());
}

#[test]
fn any_tool_grabs_a_shape_and_draws_on_empty_space() {
    let mut ed = Editor::new(200, 200);
    ed.tool = Tool::Rect;
    drag(&mut ed, pt(10.0, 10.0), pt(50.0, 50.0));
    ed.selected = None;
    // On the outline: selects and moves it, with the rectangle tool still chosen.
    ed.tool = Tool::Arrow;
    drag(&mut ed, pt(10.0, 30.0), pt(20.0, 40.0));
    assert_eq!(ed.doc.shapes.len(), 1);
    assert_eq!(ed.selected, Some(0));
    assert!(matches!(ed.doc.shapes[0], Shape::Rect { rect, .. } if rect.min == pt(20.0, 20.0)));
    // Inside the box is empty space: a new arrow.
    drag(&mut ed, pt(35.0, 35.0), pt(45.0, 45.0));
    assert_eq!(ed.doc.shapes.len(), 2);
    assert_eq!(ed.tool, Tool::Arrow);
}

#[test]
fn handles_resize_the_selection_in_one_undo_step() {
    let mut ed = Editor::new(200, 200);
    ed.tool = Tool::Blur;
    drag(&mut ed, pt(10.0, 10.0), pt(50.0, 50.0));
    assert_eq!(ed.selected, Some(0));
    assert_eq!(
        ed.hover(pt(50.0, 50.0), 4.0),
        Some(Hover::Handle(Handle::Rect(4)))
    );
    drag(&mut ed, pt(51.0, 49.0), pt(90.0, 70.0));
    assert_eq!(
        ed.doc.shapes[0].bounds(),
        RectF::from_points(pt(10.0, 10.0), pt(90.0, 70.0))
    );
    assert!(ed.undo());
    assert_eq!(
        ed.doc.shapes[0].bounds(),
        RectF::from_points(pt(10.0, 10.0), pt(50.0, 50.0))
    );
}

#[test]
fn arrow_ends_drag_on_their_own() {
    let mut ed = Editor::new(200, 200);
    drag(&mut ed, pt(10.0, 10.0), pt(100.0, 10.0));
    drag(&mut ed, pt(100.0, 10.0), pt(100.0, 80.0));
    assert!(matches!(ed.doc.shapes[0], Shape::Arrow { from, to, .. }
        if from == pt(10.0, 10.0) && to == pt(100.0, 80.0)));
}

#[test]
fn the_crop_resizes_by_its_handles_and_draws_over_shapes() {
    let mut ed = Editor::new(400, 300);
    ed.tool = Tool::Rect;
    drag(&mut ed, pt(50.0, 50.0), pt(150.0, 150.0));
    ed.tool = Tool::Crop;
    // Starting on the rectangle's outline still crops.
    drag(&mut ed, pt(50.0, 100.0), pt(200.0, 200.0));
    assert!(matches!(ed.doc.shapes[0], Shape::Rect { rect, .. } if rect.min == pt(50.0, 50.0)));
    assert_eq!(ed.doc.output_rect(), (50, 100, 150, 100));
    drag(&mut ed, pt(200.0, 150.0), pt(300.0, 150.0));
    assert_eq!(ed.doc.output_rect(), (50, 100, 250, 100));
    assert!(ed.undo());
    assert_eq!(ed.doc.output_rect(), (50, 100, 150, 100));
}

#[test]
fn style_changes_apply_to_the_selection_and_undo() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Pen;
    drag(&mut ed, pt(10.0, 10.0), pt(50.0, 50.0));
    ed.set_color(Rgba(0, 0, 255, 255));
    ed.set_width(9.0);
    assert_eq!(ed.doc.shapes[0].color(), Some(Rgba(0, 0, 255, 255)));
    ed.undo();
    ed.undo();
    assert_eq!(ed.doc.shapes[0].color(), Some(Rgba::RED));
    assert_eq!(
        ed.color,
        Rgba(0, 0, 255, 255),
        "the tool keeps the new colour"
    );
}

#[test]
fn text_is_placed_edited_and_removed_when_emptied() {
    let mut ed = Editor::new(100, 100);
    ed.tool = Tool::Text;
    assert_eq!(
        ed.press(pt(5.0, 5.0), false),
        Some(Gesture::PlaceText(pt(5.0, 5.0)))
    );
    assert!(ed.doc.shapes.is_empty(), "nothing until typed");
    let text = |s: &str| Shape::Text {
        at: pt(5.0, 5.0),
        text: s.into(),
        size: 24.0,
        color: Rgba::RED,
    };
    ed.add(text("hello"));
    ed.tool = Tool::Select;
    ed.selected = None;
    assert_eq!(ed.press(pt(8.0, 8.0), true), Some(Gesture::EditText(0)));
    ed.replace(0, text("hello world"));
    ed.replace(0, text("   "));
    assert!(ed.doc.shapes.is_empty());
    ed.undo();
    assert_eq!(ed.doc.shapes[0], text("hello world"));
}

#[test]
fn crop_delete_and_two_hundred_undo_steps() {
    let mut ed = Editor::new(400, 300);
    ed.tool = Tool::Crop;
    drag(&mut ed, pt(10.0, 10.0), pt(110.0, 60.0));
    assert_eq!(ed.doc.output_rect(), (10, 10, 100, 50));
    ed.tool = Tool::Pen;
    for i in 0..250 {
        drag(&mut ed, pt(i as f32 * 10.0, 1.0), pt(i as f32 * 10.0, 9.0));
    }
    ed.delete_selected();
    assert_eq!(ed.doc.shapes.len(), 249);
    // 200 undos: the delete, then 199 of the 250 pens.
    for _ in 0..200 {
        assert!(ed.undo());
    }
    assert_eq!(ed.doc.shapes.len(), 51);
    assert!(ed.doc.crop.is_some());
}
