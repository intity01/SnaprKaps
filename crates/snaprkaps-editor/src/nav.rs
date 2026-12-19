//! Zooming and panning the canvas with the mouse: Ctrl+wheel zooms about the pointer, the
//! wheel scrolls (Shift+wheel sideways), and Space+drag or a middle- or right-button drag pans.

use egui::{Event, Key, PointerButton, Rect};
use snaprkaps_annotate::shape::{Pt, RectF};
use snaprkaps_annotate::Zoom;

use crate::paint::Map;
use crate::view::View;

/// Points scrolled per wheel notch.
const NOTCH_PT: f32 = 60.0;

/// The part of the canvas that no bar covers, in screen pixels. The picture is fitted into it,
/// and every part of a larger one can be moved there.
pub fn viewport(r: Rect, ppp: f32) -> RectF {
    RectF {
        min: Pt::new(r.min.x * ppp, r.min.y * ppp),
        max: Pt::new(r.max.x * ppp, r.max.y * ppp),
    }
}

/// Where the image is drawn, in egui points, for the current zoom.
pub fn map_zoom(zoom: &Zoom, vp: RectF, img_size: (u32, u32), ppp: f32) -> Map {
    let o = zoom.origin(vp);
    let size = egui::vec2(img_size.0 as f32, img_size.1 as f32) * zoom.scale / ppp;
    Map {
        rect: Rect::from_min_size(egui::pos2(o.x / ppp, o.y / ppp), size),
        scale: zoom.scale / ppp,
    }
}

/// Where the image is drawn, in egui points, for the current zoom.
pub fn map(v: &View, ppp: f32) -> Map {
    map_zoom(&v.zoom, v.viewport, (v.base.width, v.base.height), ppp)
}

/// Applies wheel and pan input. Returns true while the pointer belongs to panning, so the
/// drawing tools must leave it alone this frame.
pub fn navigate(v: &mut View, ui: &egui::Ui, resp: &egui::Response, ppp: f32) -> bool {
    navigate_view(&mut v.zoom, &mut v.pan, v.viewport, ui, resp, ppp, false)
}

pub fn navigate_view(
    zoom: &mut Zoom,
    pan: &mut Option<PointerButton>,
    vp: RectF,
    ui: &egui::Ui,
    resp: &egui::Response,
    ppp: f32,
    primary_pans: bool,
) -> bool {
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
                    zoom.wheel(vp, anchor, d.y);
                } else if modifiers.shift {
                    zoom.pan(vp, d.y * NOTCH_PT * ppp, 0.0);
                } else {
                    zoom.pan(vp, -d.x * NOTCH_PT * ppp, d.y * NOTCH_PT * ppp);
                }
            }
        }
    }
    let typing = ui.ctx().wants_keyboard_input();
    let space = !typing && ui.input(|i| i.key_down(Key::Space));
    let (primary_pressed, primary_down, other_pressed) = ui.input(|i| {
        let other = [PointerButton::Middle, PointerButton::Secondary]
            .into_iter()
            .find(|b| i.pointer.button_pressed(*b));
        (
            i.pointer.button_pressed(PointerButton::Primary),
            i.pointer.button_down(PointerButton::Primary),
            other,
        )
    });
    if pan.is_none() && hovered {
        // Middle or right button: hold to grab the image, release to let go. Not during a
        // left-button drag, whose release the drawing tools still need.
        if let Some(b) = other_pressed.filter(|_| !primary_down) {
            *pan = Some(b);
        } else if primary_pressed && (space || primary_pans) {
            *pan = Some(PointerButton::Primary);
        }
    }
    let Some(button) = *pan else {
        if space && hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        return false;
    };
    if ui.input(|i| i.pointer.button_down(button)) {
        zoom.pan(vp, delta.x * ppp, delta.y * ppp);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else {
        *pan = None;
    }
    true
}
