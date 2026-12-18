//! The frame's options in the editor's glass Frame panel: the same settings as in
//! Settings > Editor, in one narrow column.

use egui::{emath::Numeric, pos2, vec2, Color32, CornerRadius, FontId, Rect, Response, RichText};
use egui::{Sense, Stroke, TextureHandle, Ui, WidgetInfo, WidgetType};
use snaprkaps_annotate::frame::FrameBg;
use snaprkaps_core::glass;
use snaprkaps_settings::{
    FrameAspect, FrameSettings, CORNER_RANGE, PADDING_RANGE, SHADOW_RANGE, WALLPAPER_BLUR_RANGE,
};
use windows::Win32::Foundation::HWND;

use crate::deck_plate::black;
use crate::frame_swatches::BgTab;
use crate::prefs_frame::backgrounds;
use crate::prefs_pickers::{number, unseen};
use crate::prefs_ui::glass::solid;
use crate::prefs_ui::rows::controls::{focus_ring, switch};

const LABEL_W: f32 = 78.0;
const ROW_H: f32 = 24.0;
/// The chosen segment: 20% white on the dark groove.
const SEGMENT: Color32 = Color32::from_rgb(0x49, 0x47, 0x4D);
/// The part of a slider's rail after the knob.
const RAIL: Color32 = Color32::from_rgb(0x5E, 0x5C, 0x62);

/// `label`, then the control in the rest of the row.
fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_H);
        ui.spacing_mut().item_spacing.x = 10.0;
        let (r, _) = ui.allocate_exact_size(vec2(LABEL_W, ROW_H), Sense::hover());
        let font = FontId::proportional(13.5);
        let at = r.left_center();
        let color = solid(glass::TEXT_2);
        ui.painter()
            .text(at, egui::Align2::LEFT_CENTER, label, font, color);
        add(ui);
    });
}

/// A groove over the rest of the row with one equal part for each choice.
fn choice<T: PartialEq + Clone>(ui: &mut Ui, value: &mut T, choices: &[(T, &str)]) {
    let size = vec2(ui.available_width(), 30.0);
    let (well, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(well, CornerRadius::same(10), black(0.34));
    let part = (well.width() - 4.0) / choices.len() as f32;
    for (i, (choice, label)) in choices.iter().enumerate() {
        let min = well.min + vec2(2.0 + part * i as f32, 2.0);
        let r = Rect::from_min_size(min, vec2(part, 26.0));
        let resp = ui.interact(r, ui.id().with((*label, "choice")), Sense::click());
        if resp.clicked() {
            *value = choice.clone();
        }
        let on = value == choice;
        resp.widget_info(|| WidgetInfo::selected(WidgetType::RadioButton, true, on, *label));
        if on {
            ui.painter().rect_filled(r, CornerRadius::same(8), SEGMENT);
        }
        if resp.has_focus() {
            focus_ring(ui, r.shrink(2.0), 8);
        }
        let color = if on || resp.hovered() {
            glass::TEXT
        } else {
            glass::TEXT_2
        };
        let font = FontId::proportional(12.5);
        let middle = egui::Align2::CENTER_CENTER;
        ui.painter()
            .text(r.center(), middle, label, font, solid(color));
    }
}

/// A thin slider with a light knob, and its number, which can also be typed.
fn slide<T: Numeric>(
    ui: &mut Ui,
    value: &mut T,
    range: std::ops::RangeInclusive<T>,
    places: usize,
) {
    const NUMBER_W: f32 = 38.0;
    let wide = ui.available_width() - NUMBER_W - 10.0;
    let (low, high) = (range.start().to_f64(), range.end().to_f64());
    let resp = unseen(ui, |ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        ui.spacing_mut().slider_width = wide;
        let slider = egui::Slider::new(value, range.clone())
            .show_value(false)
            .clamping(egui::SliderClamping::Edits)
            .max_decimals(places);
        ui.add(slider)
    });
    let r = resp.rect;
    // egui keeps the knob this far from the ends.
    let ends = r.x_range().shrink(r.height() / 2.5);
    let part = ((value.to_f64() - low) / (high - low)).clamp(0.0, 1.0) as f32;
    let (x, y) = (ends.min + ends.span() * part, r.center().y);
    let rail = Rect::from_min_max(pos2(r.left(), y - 2.0), pos2(r.right(), y + 2.0));
    let p = ui.painter();
    p.rect_filled(rail, 2.0, RAIL);
    p.rect_filled(rail.with_max_x(x), 2.0, solid(glass::ACCENT));
    let grown = resp.hovered() || resp.dragged();
    p.circle_filled(pos2(x, y + 1.0), 9.0, black(0.3));
    let knob = if grown { 9.0 } else { 8.0 };
    p.circle_filled(pos2(x, y), knob, Color32::from_rgb(0xEC, 0xEA, 0xE4));
    if resp.has_focus() {
        focus_ring(ui, Rect::from_center_size(pos2(x, y), vec2(16.0, 16.0)), 10);
    }
    ui.allocate_ui_with_layout(
        vec2(NUMBER_W, ROW_H),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| number(ui, value, range, places..=places, ""),
    );
}

/// Every option of `style`; only the switch while the frame is off.
pub fn show(ui: &mut Ui, hwnd: HWND, style: &mut FrameSettings) {
    row(ui, "Frame", |ui| {
        switch(ui, &mut style.enabled, "Frame")
            .on_hover_text("For this picture only, added at Copy and Save");
    });
    if !style.enabled {
        let what = "Adds a background, corners and a shadow to this picture.";
        let what = RichText::new(what).size(13.0).color(solid(glass::TEXT_2));
        ui.add(egui::Label::new(what).wrap());
        return;
    }
    row(ui, "Shape", |ui| {
        let choices = [
            (FrameAspect::Auto, "Auto"),
            (FrameAspect::Ratio16x9, "16:9"),
            (FrameAspect::Ratio4x3, "4:3"),
            (FrameAspect::Ratio1x1, "1:1"),
        ];
        choice(ui, &mut style.aspect, &choices);
    });
    let kinds = [BgTab::Image, BgTab::Gradient, BgTab::Color, BgTab::Blur];
    let was = BgTab::from_bg(&style.background);
    let mut kind = was;
    choice(ui, &mut kind, &kinds.map(|k| (k, k.label(false))));
    if kind != was {
        style.background = kind.first();
    }
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        backgrounds(ui, hwnd, &mut style.background);
    });
    if matches!(style.background, FrameBg::Wallpaper | FrameBg::Image(_)) {
        let blur = &mut style.wallpaper_blur;
        row(ui, "Blur", |ui| slide(ui, blur, WALLPAPER_BLUR_RANGE, 0));
    }
    let padding = &mut style.padding;
    row(ui, "Padding", |ui| slide(ui, padding, PADDING_RANGE, 0));
    let corners = &mut style.corner_radius;
    row(ui, "Corners", |ui| slide(ui, corners, CORNER_RANGE, 0));
    let shadow = &mut style.shadow;
    row(ui, "Shadow", |ui| slide(ui, shadow, SHADOW_RANGE, 2));
    row(ui, "Window bar", |ui| {
        switch(ui, &mut style.window_bar, "Window bar");
    });
}

/// The result, small, in a dark well; a click shows it full size.
pub fn small_result(ui: &mut Ui, texture: &TextureHandle, active: bool) -> Response {
    let (well, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 142.0), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "Preview the result"));
    ui.painter()
        .rect_filled(well, CornerRadius::same(12), solid(glass::TIP_BG));
    let (size, room) = (texture.size_vec2(), well.size() - vec2(16.0, 16.0));
    let size = size * (room.x / size.x).min(room.y / size.y).min(1.0);
    egui::Image::new((texture.id(), size))
        .corner_radius(CornerRadius::same(6))
        .paint_at(ui, Rect::from_center_size(well.center(), size));
    if active || resp.hovered() || resp.has_focus() {
        let line = Stroke::new(1.5_f32, solid(glass::ACCENT));
        let inside = egui::StrokeKind::Inside;
        ui.painter()
            .rect_stroke(well, CornerRadius::same(12), line, inside);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
