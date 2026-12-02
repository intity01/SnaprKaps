//! The wide Copy and Save buttons, each showing its shortcut.

use egui::{Color32, FontId, Sense, Ui};
use phantom_kit::theme::{
    ACCENT, ACCENT_TOP, BG_CARD, BG_CARD_HOVER, TEXT_PRIMARY, TEXT_SECONDARY,
};

use crate::bar;

pub fn action(ui: &mut Ui, w: f32, name: &str, keys: &str, primary: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, bar::ICON), Sense::click());
    let bg = match (primary, resp.hovered()) {
        (true, false) => ACCENT,
        (true, true) => ACCENT_TOP,
        (false, false) => BG_CARD,
        (false, true) => BG_CARD_HOVER,
    };
    ui.painter().rect_filled(r, 8.0, bg);
    let p = ui.painter();
    let name_c = if primary {
        Color32::WHITE
    } else {
        TEXT_PRIMARY
    };
    let keys_c = if primary {
        Color32::from_white_alpha(190)
    } else {
        TEXT_SECONDARY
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
