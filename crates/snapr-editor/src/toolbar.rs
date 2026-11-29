//! The toolbar: tools with their names, colour and width, undo/redo, zoom, Copy and Save,
//! laid out in groups by `bar::plan` for the window's width.

use std::sync::OnceLock;

use egui::{Align, Color32, FontId, Layout, Rect, Sense, Stroke, Ui};
use phantom_kit::theme::{
    ACCENT, ACCENT_TOP, BG_CARD, BG_CARD_HOVER, BG_WINDOW, BORDER_LIGHT, TEXT_PRIMARY,
    TEXT_SECONDARY, TEXT_TERTIARY,
};
use snapr_annotate::Tool;

use crate::bar::{self, Group, Names};
pub use crate::bar::{height, MIN_WIDTH};
use crate::canvas::commit_text;
use crate::view::View;
use crate::{paint, place, ui};

pub fn names() -> &'static Names {
    static N: OnceLock<Names> = OnceLock::new();
    N.get_or_init(|| Names {
        thai: place::thai_ui(),
    })
}

pub fn show(v: &mut View, ctx: &egui::Context) {
    let w = ctx.screen_rect().width();
    let plan = bar::plan(w, v.palette.len());
    let margin = egui::Margin::symmetric(bar::MARGIN as i8, bar::PAD as i8);
    egui::TopBottomPanel::top("toolbar")
        .exact_height(bar::height_for(&plan))
        .frame(egui::Frame::new().fill(BG_WINDOW).inner_margin(margin))
        .show_separator_line(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(bar::GAP, bar::ROW_GAP);
            let row_h = bar::button(plan.labels);
            for row in &plan.rows {
                let size = egui::vec2(ui.available_width(), row_h);
                ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
                    for (i, g) in row.iter().enumerate() {
                        if *g == Group::Output {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                output(v, ui)
                            });
                            continue;
                        }
                        if i > 0 {
                            separator(ui, row_h);
                        }
                        group(v, ui, *g, plan.labels);
                    }
                });
            }
        });
}

fn separator(ui: &mut Ui, h: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(bar::SEP - 2.0 * bar::GAP, h), Sense::hover());
    let (x, y) = (r.center().x, r.center().y);
    ui.painter().line_segment(
        [egui::pos2(x, y - h * 0.35), egui::pos2(x, y + h * 0.35)],
        Stroke::new(1.0_f32, BORDER_LIGHT),
    );
}

fn group(v: &mut View, ui: &mut Ui, g: Group, labels: bool) {
    let n = names();
    match g {
        Group::Tools => {
            for t in Tool::ALL {
                let tip = format!("{} ({})", n.tool(t), t.key());
                let label = labels.then(|| n.tool(t));
                let on = v.ed.tool == t;
                let resp = button(ui, labels, on, true, label, |p, r, c| {
                    paint::tool_icon(p, r, t, c)
                });
                if resp.on_hover_text(tip).clicked() {
                    commit_text(v);
                    v.ed.tool = t;
                }
            }
        }
        Group::History => {
            let undo = n.pick("Undo", "ย้อน");
            let can = v.ed.history.can_undo();
            let r = button(ui, labels, false, can, labels.then_some(undo), |p, r, c| {
                paint::history_icon(p, r, false, c)
            });
            if r.on_hover_text(format!("{undo} (Ctrl+Z)")).clicked() {
                v.ed.undo();
            }
            let redo = n.pick("Redo", "ทำซ้ำ");
            let can = v.ed.history.can_redo();
            let r = button(ui, labels, false, can, labels.then_some(redo), |p, r, c| {
                paint::history_icon(p, r, true, c)
            });
            if r.on_hover_text(format!("{redo} (Ctrl+Y)")).clicked() {
                v.ed.redo();
            }
            let uncrop = n.pick("Uncrop", "เลิกครอป");
            let can = v.ed.doc.crop.is_some();
            let r = button(
                ui,
                labels,
                false,
                can,
                labels.then_some(uncrop),
                |p, r, c| paint::tool_icon(p, r, Tool::Crop, c),
            );
            if r.on_hover_text(uncrop).clicked() {
                v.ed.clear_crop();
            }
        }
        Group::Style => style(v, ui),
        Group::Zoom => zoom(v, ui),
        Group::Output => output(v, ui),
    }
}

/// A square button with an icon and, when `label` is set, a name under it.
fn button(
    ui: &mut Ui,
    labels: bool,
    on: bool,
    enabled: bool,
    label: Option<&str>,
    icon: impl FnOnce(&egui::Painter, Rect, Color32),
) -> egui::Response {
    let side = bar::button(labels);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (r, resp) = ui.allocate_exact_size(egui::vec2(side, side), sense);
    let bg = if on {
        ACCENT
    } else if enabled && resp.hovered() {
        BG_CARD
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(r, 8.0, bg);
    let fg = match (on, enabled) {
        (true, _) => Color32::WHITE,
        (false, true) => TEXT_PRIMARY,
        (false, false) => TEXT_TERTIARY,
    };
    let icon_rect = match label {
        Some(_) => Rect::from_center_size(
            r.center_top() + egui::vec2(0.0, 17.0),
            egui::vec2(26.0, 26.0),
        ),
        None => r,
    };
    icon(ui.painter(), icon_rect, fg);
    if let Some(text) = label {
        let at = r.center_bottom() - egui::vec2(0.0, 9.0);
        let c = if on {
            Color32::WHITE
        } else {
            fg.gamma_multiply(0.85)
        };
        ui.painter().text(
            at,
            egui::Align2::CENTER_CENTER,
            text,
            FontId::proportional(11.0),
            c,
        );
    }
    resp
}

fn style(v: &mut View, ui: &mut Ui) {
    for c in v.palette.clone() {
        let (r, resp) = ui.allocate_exact_size(egui::vec2(bar::DOT, bar::DOT), Sense::click());
        ui.painter().circle_filled(r.center(), 8.0, paint::color(c));
        if v.ed.color == c {
            ui.painter()
                .circle_stroke(r.center(), 10.0, Stroke::new(1.5_f32, TEXT_PRIMARY));
        }
        if resp.clicked() {
            v.ed.set_color(c);
            if let Some(tb) = &mut v.text {
                tb.color = c;
            }
        }
    }
    ui.add_space(bar::GAP);
    for w in ui::WIDTHS {
        let (r, resp) =
            ui.allocate_exact_size(egui::vec2(bar::WIDTH_BTN, bar::WIDTH_BTN), Sense::click());
        let on = (v.ed.width - w).abs() < 0.01;
        if on || resp.hovered() {
            ui.painter().rect_filled(r, 6.0, BG_CARD);
        }
        ui.painter()
            .circle_filled(r.center(), w / 2.0 + 1.0, TEXT_PRIMARY);
        let tip = format!("{} {w}", names().pick("Width", "ความหนา"));
        if resp.on_hover_text(tip).clicked() {
            v.ed.set_width(w);
        }
    }
}

fn text_button(ui: &mut Ui, w: f32, text: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(egui::vec2(w, bar::ICON), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, 8.0, BG_CARD);
    }
    ui.painter().text(
        r.center(),
        egui::Align2::CENTER_CENTER,
        text,
        FontId::proportional(15.0),
        TEXT_PRIMARY,
    );
    resp
}

fn zoom(v: &mut View, ui: &mut Ui) {
    let n = names();
    let vp = v.viewport;
    if text_button(ui, bar::ICON, "−")
        .on_hover_text(format!("{} (Ctrl+−)", n.pick("Zoom out", "ย่อ")))
        .clicked()
    {
        v.zoom.step(vp, false);
    }
    let pct = format!("{}%", v.zoom.percent());
    let tip = n.pick(
        "Click: fit (Ctrl+0) or 100% (Ctrl+1)",
        "คลิก: พอดีหน้าต่าง (Ctrl+0) หรือ 100% (Ctrl+1)",
    );
    if text_button(ui, bar::PERCENT, &pct)
        .on_hover_text(tip)
        .clicked()
    {
        if v.zoom.fit && v.zoom.scale < 1.0 {
            v.zoom.actual(vp);
        } else {
            v.zoom.fit(vp);
        }
    }
    if text_button(ui, bar::ICON, "+")
        .on_hover_text(format!("{} (Ctrl++)", n.pick("Zoom in", "ขยาย")))
        .clicked()
    {
        v.zoom.step(vp, true);
    }
}

/// Copy (prominent, rightmost) and Save, each with its shortcut.
fn output(v: &mut View, ui: &mut Ui) {
    let n = names();
    if action(ui, bar::COPY, n.pick("Copy", "คัดลอก"), "Ctrl+C", true).clicked() {
        ui::copy(v);
    }
    if action(ui, bar::SAVE, n.pick("Save", "บันทึก"), "Ctrl+S", false).clicked() {
        ui::save(v);
    }
}

fn action(ui: &mut Ui, w: f32, name: &str, keys: &str, primary: bool) -> egui::Response {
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
