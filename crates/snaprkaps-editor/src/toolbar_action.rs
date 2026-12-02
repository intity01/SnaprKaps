//! The wide Copy and Save buttons, each showing its shortcut.

use egui::{Color32, FontId, Sense, Ui};

use crate::bar;
use crate::tokens::{ACCENT, ACCENT_HOVER, ON_ACCENT, PLATE, RAISED, TEXT, TEXT_2};

pub fn action(ui: &mut Ui, w: f32, name: &str, keys: &str, primary: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, bar::ICON), Sense::click());
    let bg = match (primary, resp.hovered()) {
        (true, false) => ACCENT,
        (true, true) => ACCENT_HOVER,
        (false, false) => RAISED,
        (false, true) => PLATE,
    };
    ui.painter().rect_filled(r, 8.0, bg);
    let p = ui.painter();
    let name_c = if primary { ON_ACCENT } else { TEXT };
    let keys_c = if primary {
        Color32::from_rgba_unmultiplied(0x1A, 0x1A, 0x1C, 185)
    } else {
        TEXT_2
    };
    let a = p.layout_no_wrap(name.into(), FontId::proportional(14.0), name_c);
    let b = p.layout_no_wrap(keys.into(), FontId::proportional(11.0), keys_c);
    let total = a.size().x + 8.0 + b.size().x;
    let x = r.center().x - total / 2.0;
    p.galley(
        egui::pos2(x, r.center().y - a.size().y / 2.0),
        a.clone(),
        name_c,
    );
    p.galley(
        egui::pos2(x + a.size().x + 8.0, r.center().y - b.size().y / 2.0),
        b,
        keys_c,
    );
    resp
}
