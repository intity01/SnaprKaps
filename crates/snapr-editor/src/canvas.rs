//! The canvas: the rendered image, live previews, pointer gestures and the text box.

use egui::{Color32, Key, Modifiers, Rect, Sense};
use phantom_kit::theme::ACCENT;
use snapr_annotate::shape::Pt;
use snapr_annotate::{Gesture, Rgba, Shape, Tool};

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

/// The largest rect with the image's aspect ratio that fits `avail`, never upscaled
/// beyond one image pixel per physical pixel.
fn fit(avail: Rect, img: (u32, u32), ppp: f32) -> Map {
    let natural = 1.0 / ppp;
    let scale = (avail.width() / img.0 as f32)
        .min(avail.height() / img.1 as f32)
        .min(natural);
    let size = egui::vec2(img.0 as f32, img.1 as f32) * scale;
    Map {
        rect: Rect::from_center_size(avail.center(), size),
        scale,
    }
}

pub fn canvas(v: &mut View, ui: &mut egui::Ui) {
    let tex = v.canvas();
    let m = fit(
        ui.available_rect_before_wrap(),
        (v.base.width, v.base.height),
        ui.ctx().pixels_per_point(),
    );
    let resp = ui.allocate_rect(m.rect, Sense::click_and_drag());
    let painter = ui.painter_at(m.rect);
    painter.image(
        tex.id(),
        m.rect,
        Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    pointer(v, ui, &resp, m);
    if let Some(s) = v.ed.preview() {
        paint::preview(&painter, m, s);
    }
    if let Some(c) = v.ed.crop_preview().or(v.ed.doc.crop) {
        paint::crop(&painter, m, c);
    }
    if let Some(s) = v.ed.selected.and_then(|i| v.ed.doc.shapes.get(i)) {
        paint::selection(&painter, m, s);
    }
    text_box(v, ui, m);
    if resp.hovered() {
        let icon = if v.ed.tool == Tool::Select {
            egui::CursorIcon::Default
        } else {
            egui::CursorIcon::Crosshair
        };
        ui.ctx().set_cursor_icon(icon);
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
        match v.ed.press(p, double) {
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
        egui::Stroke::new(1.0, ACCENT),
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
