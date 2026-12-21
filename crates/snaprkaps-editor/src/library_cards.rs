//! Responsive thumbnail card grid rendering for the Offline Library Hub.

use std::time::SystemTime;

use egui::{
    Align, Color32, CornerRadius, CursorIcon, Frame, Layout, Margin, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

use crate::library_data::{
    cover_uv, format_relative_age, format_size, DateRange, FilterKind, LibraryItem, MediaKind,
};
use crate::library_thumbs::ThumbPool;
use crate::library_ui::{LibraryAction, LibraryUiState};
use crate::{icons, tokens};

pub(crate) fn draw_empty(
    ui: &mut Ui,
    autosave: bool,
    has_items: bool,
    st: &mut LibraryUiState,
    thai: bool,
    act: &mut Option<LibraryAction>,
) {
    let pick = |th: &'static str, en: &'static str| if thai { th } else { en };
    tokens::card_frame().show(ui, |ui| {
        if has_items {
            ui.strong(pick("ไม่พบรายการที่ตรงกับตัวกรอง", "No matching captures"));
            if ui.button(pick("ล้างตัวกรอง", "Reset filters")).clicked() {
                st.query.clear();
                st.kind = FilterKind::All;
                st.range = DateRange::All;
            }
        } else if !autosave {
            ui.strong(pick("ยังปิดบันทึกอัตโนมัติอยู่", "Auto-save is off"));
            let msg = pick(
                "เปิดบันทึกอัตโนมัติในตั้งค่าเพื่อให้ภาพจับหน้าจอและวิดีโอเข้ามาแสดงที่นี่",
                "Turn it on and every screenshot shows up here. Clips always do.",
            );
            ui.label(RichText::new(msg).color(tokens::TEXT_2));
            if ui
                .button(pick("เปิดตั้งค่า", "Open General settings"))
                .clicked()
            {
                *act = Some(LibraryAction::OpenFileSettings);
            }
        } else {
            ui.strong(pick("ยังไม่มีไฟล์ในโฟลเดอร์นี้", "No captures in this folder yet"));
            let hint = pick(
                "กดจับภาพใหม่หรือบันทึกหน้าจอจากแถบซ้ายได้เลย",
                "Use New capture or Record screen on the left to create your first item.",
            );
            ui.label(RichText::new(hint).color(tokens::TEXT_2));
        }
    });
}

pub(crate) fn draw_grid(
    ui: &mut Ui,
    items: &[LibraryItem],
    visible: &[usize],
    thumbs: &mut ThumbPool,
    st: &mut LibraryUiState,
    thai: bool,
) -> Option<LibraryAction> {
    let now = SystemTime::now();
    let mut act = None;
    let gap = 12.0;
    let avail = ui.available_width();
    let cols = ((avail + gap) / 236.0).floor().clamp(1.0, 4.0) as usize;
    let card_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(180.0);
    for row in visible.chunks(cols) {
        // Cards of one row differ in height while a name is edited: keep their tops in line.
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
            for &idx in row {
                let item = &items[idx];
                ui.allocate_ui_with_layout(
                    Vec2::new(card_w, 10.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        draw_card(ui, item, card_w - 20.0, thumbs, st, (now, thai), &mut act);
                    },
                );
            }
        });
        ui.add_space(gap);
    }
    act
}

fn draw_card(
    ui: &mut Ui,
    item: &LibraryItem,
    inner_w: f32,
    thumbs: &mut ThumbPool,
    st: &mut LibraryUiState,
    (now, thai): (SystemTime, bool),
    act: &mut Option<LibraryAction>,
) {
    Frame::new()
        .fill(tokens::RAISED)
        .stroke(Stroke::new(1.0_f32, tokens::LINE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            let w = inner_w.max(120.0);
            let box_sz = Vec2::new(w, (w * 10.0 / 16.0).round());
            let (rect, resp) = ui.allocate_exact_size(box_sz, Sense::click());
            if let Some(tex) = thumbs.get_or_request(item) {
                let t = tex.size_vec2();
                let uv = cover_uv(t.x, t.y, box_sz.x, box_sz.y);
                ui.painter().image(tex.id(), rect, uv, Color32::WHITE);
            } else {
                ui.painter()
                    .rect_filled(rect, CornerRadius::same(6), tokens::WELL);
                let inner = Rect::from_center_size(rect.center(), Vec2::splat(34.0));
                if item.kind == MediaKind::Video {
                    ui.painter().circle_stroke(
                        rect.center(),
                        20.0,
                        Stroke::new(1.3_f32, tokens::LINE_STRONG),
                    );
                    icons::play(ui.painter(), inner, tokens::TEXT);
                } else {
                    icons::image(ui.painter(), inner, tokens::MUTED);
                }
            }
            let badge = Rect::from_min_size(
                rect.right_top() + egui::vec2(-42.0, 6.0),
                Vec2::new(36.0, 18.0),
            );
            ui.painter().rect_filled(
                badge,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(24, 24, 27, 215),
            );
            ui.painter().text(
                badge.center(),
                egui::Align2::CENTER_CENTER,
                item.ext,
                egui::FontId::proportional(10.5),
                tokens::TEXT,
            );
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(6),
                    Stroke::new(1.5_f32, tokens::ACCENT),
                    StrokeKind::Inside,
                );
            }
            if resp.clicked() {
                *act = Some(match item.kind {
                    MediaKind::Image => LibraryAction::EditImage(item.path.clone()),
                    MediaKind::Gif | MediaKind::Video => {
                        LibraryAction::OpenExternal(item.path.clone())
                    }
                });
            }
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(&item.name).strong()).truncate())
                .on_hover_text(&item.name);
            let meta = format!(
                "{} · {} · Local",
                format_relative_age(item.modified, now, thai),
                format_size(item.size_bytes)
            );
            ui.label(RichText::new(meta).small().color(tokens::TEXT_2));
            ui.add_space(4.0);
            draw_card_actions(ui, item, st, thai, act);
        });
}

fn draw_card_actions(
    ui: &mut Ui,
    item: &LibraryItem,
    st: &mut LibraryUiState,
    thai: bool,
    act: &mut Option<LibraryAction>,
) {
    if st.confirm_delete.as_ref() == Some(&item.path) {
        ui.horizontal(|ui| {
            let lbl = if thai {
                "ย้ายไปถังขยะ"
            } else {
                "Move to Trash"
            };
            if ui
                .add(egui::Button::new(RichText::new(lbl).color(tokens::ERROR)))
                .clicked()
            {
                *act = Some(LibraryAction::Trash(item.path.clone()));
            }
            if ui.button(if thai { "ยกเลิก" } else { "Cancel" }).clicked() {
                st.confirm_delete = None;
            }
        });
        return;
    }
    ui.horizontal(|ui| {
        let primary = match (item.kind, thai) {
            (MediaKind::Image, true) => "แก้ไข",
            (MediaKind::Image, false) => "Edit",
            (_, true) => "เปิด",
            (_, false) => "Open",
        };
        if ui.small_button(primary).clicked() {
            *act = Some(match item.kind {
                MediaKind::Image => LibraryAction::EditImage(item.path.clone()),
                MediaKind::Gif | MediaKind::Video => LibraryAction::OpenExternal(item.path.clone()),
            });
        }
        for (icon, tip_th, tip_en, kind) in [
            (icons::copy as fn(&_, _, _), "คัดลอก", "Copy", 0u8),
            (
                icons::folder as fn(&_, _, _),
                "แสดงใน Explorer",
                "Show in Explorer",
                1,
            ),
            (
                icons::trash as fn(&_, _, _),
                "ย้ายไปถังขยะ",
                "Move to Recycle Bin",
                2,
            ),
        ] {
            let r = icons::icon_button(ui, Vec2::splat(24.0), false, icon).on_hover_text(if thai {
                tip_th
            } else {
                tip_en
            });
            if r.clicked() {
                match kind {
                    0 => *act = Some(LibraryAction::CopyItem(item.path.clone(), item.kind)),
                    1 => *act = Some(LibraryAction::Reveal(item.path.clone())),
                    _ => st.confirm_delete = Some(item.path.clone()),
                }
            }
        }
    });
}
