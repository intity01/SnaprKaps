//! Zooming and panning the canvas with the mouse: Ctrl+wheel zooms about the pointer, the
//! wheel scrolls (Shift+wheel sideways), and Space+drag or a middle-button drag pans.

use egui::{Event, Key, PointerButton, Rect};
use snapr_annotate::shape::{Pt, RectF};

use crate::paint::Map;
use crate::view::View;

/// Points scrolled per wheel notch.
const NOTCH_PT: f32 = 60.0;

/// The canvas viewport in screen pixels.
pub fn viewport(r: Rect, ppp: f32) -> RectF {
    RectF {
        min: Pt::new(r.min.x * ppp, r.min.y * ppp),
        max: Pt::new(r.max.x * ppp, r.max.y * ppp),
    }
}

/// Where the image is drawn, in egui points, for the current zoom.
pub fn map(v: &View, ppp: f32) -> Map {
    let o = v.zoom.origin(v.viewport);
    let size = egui::vec2(v.base.width as f32, v.base.height as f32) * v.zoom.scale / ppp;
    Map {
        rect: Rect::from_min_size(egui::pos2(o.x / ppp, o.y / ppp), size),
        scale: v.zoom.scale / ppp,
    }
}

/// Applies wheel and pan input. Returns true while the pointer belongs to panning, so the
/// drawing tools must leave it alone this frame.
pub fn navigate(v: &mut View, ui: &egui::Ui, resp: &egui::Response, ppp: f32) -> bool {
    let vp = v.viewport;
    let hovered = resp.hovered();
    let (events, pos, delta) =
        ui.input(|i| (i.events.clone(), i.pointer.hover_pos(), i.pointer.delta()));
    let anchor = pos.map_or_else(
        || Pt::new((vp.min.x + vp.max.x) / 2.0, (vp.min.y + vp.max.y) / 2.0),
        |p| Pt::new(p.x * ppp, p.y * ppp),
    );
    if hovered {
        for e in &events {
            if let Event::MouseWheel {
                delta: d,
                modifiers,
                ..
            } = e
            {
                if modifiers.command {
                    v.zoom.wheel(vp, anchor, d.y);
                } else if modifiers.shift {
                    v.zoom.pan(vp, d.y * NOTCH_PT * ppp, 0.0);
                } else {
                    v.zoom.pan(vp, -d.x * NOTCH_PT * ppp, d.y * NOTCH_PT * ppp);
                }
            }
        }
    }
    let typing = ui.ctx().wants_keyboard_input();
    let space = !typing && ui.input(|i| i.key_down(Key::Space));
    let (primary_pressed, middle_pressed) = ui.input(|i| {
        (
            i.pointer.button_pressed(PointerButton::Primary),
            i.pointer.button_pressed(PointerButton::Middle),
        )
    });
    if v.pan.is_none() && hovered {
        if middle_pressed {
            v.pan = Some(PointerButton::Middle);
        } else if primary_pressed && space {
            v.pan = Some(PointerButton::Primary);
        }
    }
    let Some(button) = v.pan else {
        if space && hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        return false;
    };
    if ui.input(|i| i.pointer.button_down(button)) {
        v.zoom.pan(vp, delta.x * ppp, delta.y * ppp);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else {
        v.pan = None;
    }
    true
}
