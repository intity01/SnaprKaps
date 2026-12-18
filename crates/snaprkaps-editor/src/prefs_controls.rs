//! The controls of the Settings window: switches, segmented choices and pop-up menus, at the
//! sizes of the SNAPR-016 board. Yellow means "on"; a chosen segment is only lighter.

use egui::{pos2, vec2, Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, StrokeKind};

use crate::tokens;

#[path = "prefs_icons.rs"]
pub mod icons;
use icons::Icon;

/// The chosen segment, lighter than the well it sits in.
pub const SEGMENT_ON: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x40);
const SWITCH: egui::Vec2 = vec2(40.0, 22.0);

pub fn focus_ring(ui: &egui::Ui, r: Rect, radius: u8) {
    let ring = Stroke::new(1.0_f32, tokens::TEXT);
    let round = CornerRadius::same(radius);
    ui.painter()
        .rect_stroke(r.expand(2.0), round, ring, StrokeKind::Outside);
}

fn flip(mut resp: Response, on: &mut bool) -> Response {
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    resp
}

fn describe(ui: &egui::Ui, resp: &Response, on: bool, name: &str) {
    let enabled = ui.is_enabled();
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, on, name));
}

/// The board's quiet edge, still 3:1 on the window.
const SWITCH_EDGE: egui::Color32 = egui::Color32::from_rgb(0x6E, 0x6C, 0x74);

fn paint_switch(ui: &egui::Ui, r: Rect, on: bool, resp: &Response) {
    let (fill, edge, knob, x) = if on {
        let x = r.right() - 11.0;
        (tokens::ACCENT, tokens::ACCENT, tokens::ON_ACCENT, x)
    } else {
        let edge = if resp.hovered() {
            tokens::TEXT_2
        } else {
            SWITCH_EDGE
        };
        (tokens::CONTROL, edge, tokens::TEXT_2, r.left() + 11.0)
    };
    let edge = Stroke::new(1.0_f32, edge);
    ui.painter()
        .rect(r, CornerRadius::same(11), fill, edge, StrokeKind::Inside);
    ui.painter().circle_filled(pos2(x, r.center().y), 7.0, knob);
    if resp.has_focus() {
        focus_ring(ui, r, 13);
    }
}

/// An on/off switch whose label stands elsewhere in its row; `name` is for screen readers.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, name: &str) -> Response {
    let (r, resp) = ui.allocate_exact_size(SWITCH, Sense::click());
    let resp = flip(resp, on);
    describe(ui, &resp, *on, name);
    paint_switch(ui, r, *on, &resp);
    resp
}

/// A switch with its label after it; a click on either flips it.
pub fn check(ui: &mut egui::Ui, on: &mut bool, label: impl Into<egui::WidgetText>) -> Response {
    let text = label.into();
    let name = text.text().to_owned();
    let gap = SWITCH.x + 10.0;
    let room = (ui.available_width() - gap).max(40.0);
    let galley = text.into_galley(ui, None, room, egui::TextStyle::Body);
    let size = vec2(gap + galley.size().x, galley.size().y.max(24.0));
    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
    let resp = flip(resp, on);
    describe(ui, &resp, *on, &name);
    let at = pos2(r.left() + SWITCH.x / 2.0, r.center().y);
    paint_switch(ui, Rect::from_center_size(at, SWITCH), *on, &resp);
    let at = pos2(r.left() + gap, r.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, tokens::TEXT);
    resp
}

/// A small button that is only an icon; `name` is its tooltip and what screen readers say.
pub fn icon_only(ui: &mut egui::Ui, icon: Icon, name: &str, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (r, resp) = ui.allocate_exact_size(vec2(26.0, 26.0), sense);
    let kind = egui::WidgetType::Button;
    resp.widget_info(|| egui::WidgetInfo::labeled(kind, enabled, name));
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(r, CornerRadius::same(7), tokens::CONTROL);
    }
    if resp.has_focus() {
        focus_ring(ui, r.shrink(2.0), 5);
    }
    let color = match (enabled, resp.hovered()) {
        (false, _) => tokens::LINE_STRONG,
        (_, true) => tokens::TEXT,
        _ => tokens::TEXT_2,
    };
    let at = Rect::from_center_size(r.center(), vec2(16.0, 16.0));
    icons::draw(ui.painter(), at, icon, false, color);
    resp.on_hover_text(name)
}

/// A slider with a small handle and room to aim.
pub fn slide(ui: &mut egui::Ui, slider: egui::Slider<'_>) {
    ui.spacing_mut().interact_size.y = 20.0;
    ui.spacing_mut().button_padding.y = 0.0;
    ui.spacing_mut().slider_width = 160.0;
    ui.add(slider);
}

/// Sets `value` to one of a few choices drawn as one segmented control.
pub fn segmented<T: PartialEq + Clone>(ui: &mut egui::Ui, value: &mut T, choices: &[(T, &str)]) {
    let well = egui::Frame::new()
        .fill(tokens::WELL)
        .stroke(Stroke::new(1.0_f32, tokens::LINE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::same(2));
    well.show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for (choice, label) in choices {
            segment(ui, value, choice, label);
        }
    });
}

fn segment<T: PartialEq + Clone>(ui: &mut egui::Ui, value: &mut T, choice: &T, label: &str) {
    let font = FontId::proportional(13.0);
    let color = Color32::PLACEHOLDER;
    let text = ui.painter().layout_no_wrap(label.to_owned(), font, color);
    let size = vec2((text.size().x + 20.0).max(40.0), 24.0);
    let (r, mut resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() && value != choice {
        *value = choice.clone();
        resp.mark_changed();
    }
    let (on, enabled) = (value == choice, ui.is_enabled());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, on, label)
    });
    if on {
        ui.painter()
            .rect_filled(r, CornerRadius::same(5), SEGMENT_ON);
    }
    if resp.has_focus() {
        focus_ring(ui, r.shrink(2.0), 5);
    }
    let bright = on || resp.hovered();
    let color = if bright { tokens::TEXT } else { tokens::TEXT_2 };
    ui.painter()
        .galley(r.center() - text.size() / 2.0, text, color);
}

/// `segmented` over plain numbers, each named by `name`.
pub fn segmented_numbers<T: PartialEq + Copy>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[T],
    name: impl Fn(T) -> String,
) {
    let names: Vec<_> = choices.iter().map(|&c| (c, name(c))).collect();
    let choices: Vec<_> = names.iter().map(|(c, n)| (*c, n.as_str())).collect();
    segmented(ui, value, &choices);
}

/// Sets `value` to one of `choices` through a pop-up menu that shows the current one.
pub fn pop_up<T: PartialEq + Clone>(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut T,
    choices: &[(T, &str)],
) {
    let now = choices.iter().find(|(c, _)| c == value);
    egui::ComboBox::from_id_salt(id)
        .selected_text(now.map_or("", |(_, label)| label))
        .width(0.0)
        .icon(|ui, r, _, _, _| {
            let at = Rect::from_center_size(r.center(), vec2(14.0, 14.0));
            icons::draw(ui.painter(), at, Icon::UpDown, false, tokens::TEXT_2);
        })
        .show_ui(ui, |ui| {
            for (choice, label) in choices {
                ui.selectable_value(value, choice.clone(), *label);
            }
        });
}
