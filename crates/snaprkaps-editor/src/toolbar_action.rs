//! Primary yellow Copy CTA button with icon and short label.

use egui::{CornerRadius, FontId, Rect, Sense, Ui};

use crate::tokens::{ACCENT, ACCENT_HOVER, ON_ACCENT};
use crate::{bar, icons};

pub fn copy_button(ui: &mut Ui, w: f32, name: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, bar::ICON), Sense::click());
    let bg = if resp.hovered() { ACCENT_HOVER } else { ACCENT };
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(8), bg);
    let label = p.layout_no_wrap(name.into(), FontId::proportional(13.5), ON_ACCENT);
    let icon_side = 18.0_f32;
    let total = icon_side + 5.0 + label.size().x;
    let start_x = r.center().x - total * 0.5;
    let icon_rect = Rect::from_min_size(
        egui::pos2(start_x, r.center().y - icon_side * 0.5),
        egui::vec2(icon_side, icon_side),
    );
    icons::copy(p, icon_rect, ON_ACCENT);
    p.galley(
        egui::pos2(
            start_x + icon_side + 5.0,
            r.center().y - label.size().y * 0.5,
        ),
        label,
        ON_ACCENT,
    );
    resp
}
