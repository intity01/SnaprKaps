//! One editor window's frame: the Frame panel with its live preview, and framing the picture
//! at Copy and Save. Shapes are always drawn on the capture, never on the frame.

use egui::{RichText, TextureHandle, TextureOptions};
use snaprkaps_annotate::frame::{FrameSettings, Framer};
use snaprkaps_annotate::{export, Image};

use crate::output_preview::{self, OutputPreview};
use crate::view::View;
use crate::{frame_preview, icons, prefs_widgets, tokens, toolbar};

pub const WIDTH: f32 = 300.0;
/// The preview is rendered from the full picture, then shrunk to about this many pixels.
const PREVIEW_PIXELS: u32 = 560;

/// The frame state of one window. Changes here never touch the saved settings.
pub struct Framing {
    pub style: FrameSettings,
    pub open: bool,
    pub preview: OutputPreview,
    framer: Framer,
    /// The preview texture and what it was made from.
    shown: Option<(u64, FrameSettings, TextureHandle)>,
}

impl Framing {
    /// A window starts from the default frame; the panel is open when the frame is on.
    pub fn new(default: &FrameSettings) -> Self {
        Self {
            style: default.clone(),
            open: default.enabled,
            preview: OutputPreview::new(),
            framer: Framer::in_language(crate::place::thai_ui()),
            shown: None,
        }
    }

    pub fn is_inspecting(&self) -> bool {
        self.preview.inspecting
    }

    pub fn exit_preview(&mut self) {
        self.preview.exit();
    }

    /// `picture` as it leaves the editor, plus a warning to show if the user's background
    /// image could not be used.
    pub fn apply(&mut self, picture: Image) -> (Image, Option<String>) {
        if !self.style.enabled {
            return (picture, None);
        }
        let sys_wp = crate::wallpaper::desktop_wallpaper_path();
        self.framer
            .apply_with_wallpaper(&picture, &self.style, sys_wp.as_deref())
    }

    /// Whether the preview has to be rendered again. A change to the style shows at once; a
    /// change to the shapes waits until the pointer is up, so drawing stays smooth.
    fn stale(&self, revision: u64, drawing: bool) -> bool {
        match &self.shown {
            None => true,
            Some((was, style, _)) => *style != self.style || (*was != revision && !drawing),
        }
    }
}

/// The side panel, when it is open.
pub fn show(v: &mut View, ctx: &egui::Context) {
    if !v.framing.open {
        return;
    }
    let thai = toolbar::names().thai;
    egui::SidePanel::right("frame")
        .exact_width(WIDTH)
        .resizable(false)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(if thai { "กรอบ" } else { "Frame" });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let tip = if thai { "ปิด" } else { "Close" };
                        if icons::icon_button(ui, egui::vec2(24.0, 24.0), false, icons::close)
                            .on_hover_text(tip)
                            .clicked()
                        {
                            v.framing.open = false;
                        }
                    });
                });
                prefs_widgets::frame_controls(
                    ui,
                    Some(v.hwnd),
                    &mut v.framing.style,
                    true,
                    true,
                    thai,
                );
                ui.add_space(8.0);
                preview(v, ui, thai);
            });
        });
}

fn preview(v: &mut View, ui: &mut egui::Ui, thai: bool) {
    let (out_w, out_h) = output_preview::output_dimensions(&v.ed.doc, &v.framing.style);
    let active = v.framing.is_inspecting();
    let tip = if active {
        if thai {
            "กลับไปแก้ไข (Esc)"
        } else {
            "Back to edit (Esc)"
        }
    } else if thai {
        "ดูภาพผลลัพธ์ขนาดเต็ม"
    } else {
        "Inspect full-size output"
    };
    ui.horizontal(|ui| {
        let (icon_r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        icons::eye(
            ui.painter(),
            icon_r,
            if active {
                tokens::ACCENT
            } else {
                tokens::MUTED
            },
        );
        ui.label(
            RichText::new(format!("{out_w} × {out_h} px"))
                .monospace()
                .color(tokens::TEXT_2),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let clicked = if active {
                icons::icon_button(ui, egui::vec2(24.0, 24.0), true, icons::back)
            } else {
                icons::icon_button(ui, egui::vec2(24.0, 24.0), false, icons::expand)
            }
            .on_hover_text(tip)
            .clicked();
            if clicked {
                if active {
                    v.framing.exit_preview();
                } else {
                    output_preview::enter(v);
                }
                ui.ctx().request_repaint();
            }
        });
    });
    let drawing = ui.input(|i| {
        i.pointer.any_down()
            && i.pointer
                .press_origin()
                .is_some_and(|p| !ui.clip_rect().contains(p))
    });
    ensure_rendered(v, ui.ctx(), drawing, true, active);
    if let Some((_, _, texture)) = &v.framing.shown {
        if frame_preview::show_fitted_clickable(ui, texture, active)
            .on_hover_text(tip)
            .clicked()
        {
            if active {
                v.framing.exit_preview();
            } else {
                output_preview::enter(v);
            }
            ui.ctx().request_repaint();
        }
    }
}

/// Renders the current document + frame once and refreshes thumbnail and/or full-res output cache.
pub fn ensure_rendered(
    v: &mut View,
    ctx: &egui::Context,
    drawing: bool,
    need_thumb: bool,
    need_full: bool,
) {
    let revision = v.ed.revision;
    let thumb_stale = need_thumb && v.framing.stale(revision, drawing);
    let full_stale = need_full && v.framing.preview.is_stale(revision, &v.framing.style);
    if !thumb_stale && !full_stale {
        return;
    }
    let picture = export::export(&v.base, &v.ed.doc, v.fonts.as_deref());
    let (framed, warning) = v.framing.apply(picture);
    if let Some(message) = warning {
        v.warn(message);
    }
    if thumb_stale {
        let small = frame_preview::shrunk(&framed, PREVIEW_PIXELS);
        let texture = ctx.load_texture("frame-preview", small, TextureOptions::LINEAR);
        v.framing.shown = Some((revision, v.framing.style.clone(), texture));
    }
    if full_stale {
        v.framing
            .preview
            .update(ctx, revision, &v.framing.style, &framed);
    }
}

/// Compact icon buttons in the canvas's top-right corner to inspect Output or open the Frame panel.
pub fn open_button(v: &mut View, ui: &mut egui::Ui) {
    if v.framing.open || v.framing.is_inspecting() {
        return;
    }
    let thai = toolbar::names().thai;
    let btn_sz = egui::vec2(32.0, 32.0);
    let frame_corner = ui.max_rect().right_top() + egui::vec2(-btn_sz.x - 10.0, 10.0);
    let out_corner = frame_corner + egui::vec2(-btn_sz.x - 6.0, 0.0);
    let out_tip = if thai {
        "ดูภาพผลลัพธ์ขนาดเต็ม"
    } else {
        "Output preview"
    };
    let out_resp = ui
        .allocate_new_ui(
            egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(out_corner, btn_sz)),
            |ui| icons::icon_button(ui, btn_sz, false, icons::eye),
        )
        .inner;
    if out_resp.on_hover_text(out_tip).clicked() {
        output_preview::enter(v);
        ui.ctx().request_repaint();
    }
    let frame_tip = if thai { "กรอบ" } else { "Frame" };
    let frame_resp = ui
        .allocate_new_ui(
            egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(frame_corner, btn_sz)),
            |ui| icons::icon_button(ui, btn_sz, v.framing.style.enabled, icons::frame),
        )
        .inner;
    if frame_resp.on_hover_text(frame_tip).clicked() {
        v.framing.open = true;
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_and_save_are_framed_only_while_the_frame_is_on() {
        let picture = Image::filled(40, 30, [1, 2, 3, 255]);
        let mut off = Framing::new(&FrameSettings::default());
        assert!(!off.open);
        assert_eq!(off.apply(picture.clone()).0, picture);
        off.style.enabled = true;
        let (framed, warning) = off.apply(picture);
        assert_eq!((framed.width, framed.height), (168, 158));
        assert_eq!(warning, None);
    }

    #[test]
    fn a_window_starts_with_the_panel_open_when_the_default_frame_is_on() {
        let on = FrameSettings {
            enabled: true,
            ..Default::default()
        };
        let framing = Framing::new(&on);
        assert!(framing.open && framing.style == on);
        assert!(framing.stale(0, true), "nothing shown yet");
    }
}
