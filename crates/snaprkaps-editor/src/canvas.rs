//! The canvas: the rendered image, live previews, pointer gestures and the text box.

use egui::{CursorIcon, Key, Modifiers, Sense};
use phantom_kit::theme::ACCENT;
use snaprkaps_annotate::handles::Handle;
use snaprkaps_annotate::shape::Pt;
use snaprkaps_annotate::{Gesture, Hover, Rgba, Shape, Tool};

use crate::nav;
use crate::paint::{self, Map};
use crate::view::View;

/// A text box open on the canvas: a new text (`index: None`) or an existing one.
pub struct TextBox {
    pub index: Option<usize>,
    pub at: Pt,
    pub text: String,
    pub size: f32,
    pub color: Rgba,
    pub focus: bool,
}

pub fn canvas(v: &mut View, ui: &mut egui::Ui) {
    let avail = ui.available_rect_before_wrap();
    let ppp = ui.ctx().pixels_per_point();
    v.viewport = nav::viewport(avail, ppp);
    let resp = ui.allocate_rect(avail, Sense::click_and_drag());
    let panning = nav::navigate(v, ui, &resp, ppp);
    v.zoom.layout(v.viewport);
    let m = nav::map(v, ppp);
    let painter = ui.painter_at(avail);
    v.paint_canvas(&painter, m.rect, m.scale);
    if !panning {
        pointer(v, ui, &resp, m);
    }
    if let Some(s) = v.ed.preview() {
        paint::preview(&painter, m, s);
    }
    if let Some(c) = v.ed.crop_preview().or(v.ed.doc.crop) {
        paint::crop(&painter, m, c);
    }
    if let Some(s) = v.ed.selected.and_then(|i| v.ed.doc.shapes.get(i)) {
        paint::selection(&painter, m, s);
    }
    paint::handles(&painter, m, &v.ed.handles());
    if let Some((msg, _)) = &v.note {
        paint::note(&painter, avail, msg);
    }
    text_box(v, ui, m);
    if resp.hovered() && !panning && !ui.input(|i| i.key_down(Key::Space)) {
        let hover = ui.input(|i| i.pointer.hover_pos());
        let over = hover.and_then(|p| v.ed.hover(m.to_image(p), reach(m)));
        ui.ctx().set_cursor_icon(cursor(v.ed.tool, over));
    }
}

/// How close, in image pixels, the pointer must be to grab a shape: 5 points on screen.
fn reach(m: Map) -> f32 {
    5.0 / m.scale
}

fn cursor(tool: Tool, over: Option<Hover>) -> CursorIcon {
    match over {
        Some(Hover::Handle(Handle::Rect(i))) => match i % 4 {
            0 => CursorIcon::ResizeNwSe,
            1 => CursorIcon::ResizeVertical,
            2 => CursorIcon::ResizeNeSw,
            _ => CursorIcon::ResizeHorizontal,
        },
        Some(Hover::Handle(_)) => CursorIcon::Crosshair,
        Some(Hover::Shape) => CursorIcon::Move,
        None if tool == Tool::Select => CursorIcon::Default,
        None => CursorIcon::Crosshair,
    }
}

fn pointer(v: &mut View, ui: &egui::Ui, resp: &egui::Response, m: Map) {
    let (pressed, released, double, pos) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_released(),
            i.pointer
                .button_double_clicked(egui::PointerButton::Primary),
            i.pointer.interact_pos(),
        )
    });
    let Some(pos) = pos else { return };
    let p = m.to_image(pos);
    if pressed && resp.hovered() {
        commit_text(v);
        match v.ed.press_within(p, double, reach(m)) {
            Some(Gesture::PlaceText(at)) => {
                let size = (v.ed.width * 6.0).clamp(10.0, 200.0);
                v.text = Some(TextBox {
                    index: None,
                    at,
                    text: String::new(),
                    size,
                    color: v.ed.color,
                    focus: true,
                });
            }
            Some(Gesture::EditText(i)) => {
                if let Some(Shape::Text {
                    at,
                    text,
                    size,
                    color,
                }) = v.ed.doc.shapes.get(i).cloned()
                {
                    v.text = Some(TextBox {
                        index: Some(i),
                        at,
                        text,
                        size,
                        color,
                        focus: true,
                    });
                }
            }
            None => {}
        }
    } else if resp.dragged() {
        v.ed.drag_to(p);
    }
    if released {
        v.ed.release(p);
    }
}

fn text_box(v: &mut View, ui: &mut egui::Ui, m: Map) {
    let Some(tb) = &mut v.text else { return };
    let font = egui::FontId::proportional((tb.size * m.scale).max(8.0));
    let edit = egui::TextEdit::multiline(&mut tb.text)
        .font(font)
        .text_color(paint::color(tb.color))
        .frame(false)
        .desired_width(
            f32::INFINITY
                .min(m.rect.right() - m.to_screen(tb.at).x)
                .max(40.0),
        )
        .desired_rows(1)
        .return_key(egui::KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter));
    let area = egui::Area::new(egui::Id::new("text-box"))
        .fixed_pos(m.to_screen(tb.at))
        .order(egui::Order::Foreground);
    let resp = area.show(ui.ctx(), |ui| ui.add(edit)).inner;
    if tb.focus {
        resp.request_focus();
        tb.focus = false;
    }
    ui.painter().rect_stroke(
        resp.rect.expand(2.0),
        2.0,
        egui::Stroke::new(1.0_f32, ACCENT),
        egui::StrokeKind::Outside,
    );
    let done =
        ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift || i.key_pressed(Key::Escape));
    if done || resp.lost_focus() {
        commit_text(v);
    }
}

/// Puts the open text box's text into the document (or removes an emptied one).
pub fn commit_text(v: &mut View) {
    let Some(tb) = v.text.take() else { return };
    let shape = Shape::Text {
        at: tb.at,
        text: tb.text.trim_end().to_string(),
        size: tb.size,
        color: tb.color,
    };
    match tb.index {
        Some(i) => v.ed.replace(i, shape),
        None if !tb.text.trim().is_empty() => v.ed.add(shape),
        None => {}
    }
}
