//! Direction A2 UI layout for the Offline Library Hub (`#18181B` graphite + `#FFC93C` accent).

use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime};

use egui::{Align, ComboBox, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::library_bridge::LibraryHost;
use crate::library_cards::{draw_empty, draw_grid};
use crate::library_data::{
    counts, filter_and_sort, DateRange, FilterKind, LibraryItem, MediaKind, SortBy,
};
use crate::library_thumbs::ThumbPool;
use crate::tokens;

const STATUS_TTL: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct LibraryUiState {
    pub query: String,
    pub kind: FilterKind,
    pub range: DateRange,
    pub sort: SortBy,
    pub confirm_delete: Option<PathBuf>,
    pub status: Option<(String, bool, Instant)>,
}

pub enum LibraryAction {
    NewCapture,
    NewRecord,
    OpenSettings,
    /// Settings at Files, where auto-save is.
    OpenFileSettings,
    OpenFolder,
    Refresh,
    EditImage(PathBuf),
    OpenExternal(PathBuf),
    CopyItem(PathBuf, MediaKind),
    Reveal(PathBuf),
    Trash(PathBuf),
}

pub fn show(
    ctx: &egui::Context,
    host: &LibraryHost,
    items: &[LibraryItem],
    thumbs: &mut ThumbPool,
    st: &mut LibraryUiState,
    thai: bool,
) -> Option<LibraryAction> {
    if st
        .status
        .as_ref()
        .is_some_and(|(_, _, t)| t.elapsed() >= STATUS_TTL)
    {
        st.status = None;
    }
    let mut act = None;
    let refresh_key = ctx.input(|i| {
        i.key_pressed(egui::Key::F5) || (i.modifiers.command && i.key_pressed(egui::Key::R))
    });
    if refresh_key {
        act = Some(LibraryAction::Refresh);
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && st.confirm_delete.take().is_none() {
        st.query.clear();
    }

    draw_sidebar(ctx, items, st, thai, &mut act);
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(tokens::GROUND)
                .inner_margin(Margin::same(20)),
        )
        .show(ctx, |ui| {
            draw_header(ui, host, items.len(), st, thai, &mut act);
            ui.add_space(10.0);
            draw_filters(ui, st, thai);
            // The message has a place of its own, so the cards do not jump when it comes and goes.
            let place = egui::vec2(ui.available_width(), 24.0);
            ui.allocate_ui_with_layout(place, Layout::left_to_right(Align::Center), |ui| {
                ui.set_min_size(place);
                if let Some((msg, is_err, _)) = &st.status {
                    let col = if *is_err { tokens::WARN } else { tokens::OK };
                    ui.add(egui::Label::new(RichText::new(msg).small().color(col)).truncate());
                }
            });
            let now = SystemTime::now();
            let visible = filter_and_sort(items, &st.query, st.kind, st.range, st.sort, now);
            if visible.is_empty() {
                draw_empty(
                    ui,
                    host.autosave_enabled,
                    !items.is_empty(),
                    st,
                    thai,
                    &mut act,
                );
            } else {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if let Some(grid_act) = draw_grid(ui, items, &visible, thumbs, st, thai) {
                            act = Some(grid_act);
                        }
                    });
            }
        });
    act
}

fn draw_sidebar(
    ctx: &egui::Context,
    items: &[LibraryItem],
    st: &mut LibraryUiState,
    thai: bool,
    act: &mut Option<LibraryAction>,
) {
    let (n_all, n_shots, n_recs) = counts(items);
    let side_res = egui::SidePanel::left("lib-sidebar")
        .exact_width(196.0)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(tokens::WELL)
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong(RichText::new("SnaprKaps").size(15.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new("Local").small().color(tokens::MUTED));
                });
            });
            ui.add_space(10.0);
            let w = ui.available_width();
            let pick = |th: &'static str, en: &'static str| if thai { th } else { en };
            if ui
                .add_sized(
                    [w, 32.0],
                    tokens::accent_button(pick("จับภาพใหม่", "New capture")),
                )
                .clicked()
            {
                *act = Some(LibraryAction::NewCapture);
            }
            ui.add_space(6.0);
            if ui
                .add_sized(
                    [w, 30.0],
                    egui::Button::new(pick("บันทึกหน้าจอ", "Record screen")),
                )
                .clicked()
            {
                *act = Some(LibraryAction::NewRecord);
            }
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(6.0);
            for (kind, th, en, count) in [
                (FilterKind::All, "ทั้งหมด", "All", n_all),
                (FilterKind::Screenshots, "ภาพหน้าจอ", "Screenshots", n_shots),
                (FilterKind::Recordings, "วิดีโอ / GIF", "Recordings", n_recs),
            ] {
                let lbl = format!("{}  ({count})", if thai { th } else { en });
                if ui.selectable_label(st.kind == kind, lbl).clicked() {
                    st.kind = kind;
                    st.confirm_delete = None;
                }
            }
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                if ui.button(pick("ตั้งค่า", "Settings")).clicked() {
                    *act = Some(LibraryAction::OpenSettings);
                }
                if ui.button(pick("เปิดโฟลเดอร์", "Open folder")).clicked()
                {
                    *act = Some(LibraryAction::OpenFolder);
                }
            });
        });
    let r = side_res.response.rect;
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Background,
        egui::Id::new("lib-side-line"),
    ))
    .vline(r.right(), r.y_range(), Stroke::new(1.0_f32, tokens::LINE));
}

fn draw_header(
    ui: &mut Ui,
    host: &LibraryHost,
    total: usize,
    st: &mut LibraryUiState,
    thai: bool,
    act: &mut Option<LibraryAction>,
) {
    let pick = |th: &'static str, en: &'static str| if thai { th } else { en };
    ui.horizontal(|ui| {
        ui.heading(RichText::new(pick("คลังงาน", "Library")).size(20.0));
        ui.add_space(6.0);
        let count_lbl = if thai {
            format!("{total} รายการ")
        } else {
            format!("{total} items")
        };
        ui.label(RichText::new(count_lbl).color(tokens::TEXT_2));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button(pick("รีเฟรช", "Refresh")).clicked() {
                st.confirm_delete = None;
                *act = Some(LibraryAction::Refresh);
            }
            let folder_txt = host.folder.display().to_string();
            ui.label(RichText::new(&folder_txt).small().color(tokens::MUTED))
                .on_hover_text(folder_txt);
        });
    });
}

fn draw_filters(ui: &mut Ui, st: &mut LibraryUiState, thai: bool) {
    let pick = |th: &'static str, en: &'static str| if thai { th } else { en };
    ui.horizontal(|ui| {
        ui.add(
            TextEdit::singleline(&mut st.query)
                .hint_text(pick("ค้นหาชื่อไฟล์…", "Search captures…"))
                .desired_width(220.0),
        );
        if !st.query.is_empty() && ui.small_button("×").clicked() {
            st.query.clear();
        }
        ui.add_space(8.0);
        for (range, th, en) in [
            (DateRange::All, "ทั้งหมด", "All"),
            (DateRange::Last7Days, "7 วัน", "7d"),
            (DateRange::Last30Days, "30 วัน", "30d"),
        ] {
            ui.selectable_value(&mut st.range, range, pick(th, en));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let sort_lbl = match st.sort {
                SortBy::Newest => pick("ใหม่สุด", "Newest"),
                SortBy::Oldest => pick("เก่าสุด", "Oldest"),
                SortBy::Name => pick("ชื่อ A–Z", "Name A–Z"),
            };
            ComboBox::from_id_salt("lib-sort")
                .selected_text(sort_lbl)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut st.sort, SortBy::Newest, pick("ใหม่สุด", "Newest"));
                    ui.selectable_value(&mut st.sort, SortBy::Oldest, pick("เก่าสุด", "Oldest"));
                    ui.selectable_value(&mut st.sort, SortBy::Name, pick("ชื่อ A–Z", "Name A–Z"));
                });
        });
    });
}
