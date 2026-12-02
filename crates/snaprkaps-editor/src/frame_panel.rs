//! One editor window's frame: the Frame panel with its live preview, and framing the picture
//! at Copy and Save. Shapes are always drawn on the capture, never on the frame.

use egui::{RichText, TextureHandle, TextureOptions};
use snaprkaps_annotate::frame::{FrameSettings, Framer};
use snaprkaps_annotate::{export, Image};

use crate::view::View;
use crate::{frame_preview, prefs_widgets, tokens, toolbar};

pub const WIDTH: f32 = 300.0;
/// The preview is rendered from the full picture, then shrunk to about this many pixels.
const PREVIEW_PIXELS: u32 = 560;

/// The frame state of one window. Changes here never touch the saved settings.
pub struct Framing {
    pub style: FrameSettings,
    pub open: bool,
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
            framer: Framer::in_language(crate::place::thai_ui()),
            shown: None,
        }
    }

    /// `picture` as it leaves the editor, plus a warning to show if the user's background
    /// image could not be used.
    pub fn apply(&mut self, picture: Image) -> (Image, Option<String>) {
        if !self.style.enabled {
            return (picture, None);
        }
        self.framer.apply(&picture, &self.style)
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
                        if ui.button("×").clicked() {
                            v.framing.open = false;
                        }
                    });
                });
                prefs_widgets::frame_controls(ui, Some(v.hwnd), &mut v.framing.style, true, thai);
                ui.add_space(8.0);
                preview(v, ui);
                let note = if thai {
                    "มีผลกับภาพนี้เท่านั้น ใส่กรอบตอนคัดลอกหรือบันทึก"
                } else {
                    "For this picture only. The frame is added at Copy and Save."
                };
                ui.label(RichText::new(note).color(tokens::MUTED));
            });
        });
}

fn preview(v: &mut View, ui: &mut egui::Ui) {
    let revision = v.ed.revision;
    let drawing = ui.input(|i| {
        i.pointer.any_down()
            && i.pointer
                .press_origin()
                .is_some_and(|p| !ui.clip_rect().contains(p))
    });
    if v.framing.stale(revision, drawing) {
        let picture = export::export(&v.base, &v.ed.doc, v.fonts.as_deref());
        let (framed, warning) = v.framing.apply(picture);
        if let Some(message) = warning {
            v.warn(message);
        }
        let small = frame_preview::shrunk(&framed, PREVIEW_PIXELS);
        let texture = ui
            .ctx()
            .load_texture("frame-preview", small, TextureOptions::LINEAR);
        v.framing.shown = Some((revision, v.framing.style.clone(), texture));
    }
    if let Some((_, _, texture)) = &v.framing.shown {
        frame_preview::show_fitted(ui, texture);
    }
}

/// A button in the canvas's top-right corner that opens the panel.
pub fn open_button(v: &mut View, ui: &mut egui::Ui) {
    if v.framing.open {
        return;
    }
    let thai = toolbar::names().thai;
    let label = if thai { "กรอบ" } else { "Frame" };
    let size = egui::vec2(72.0, 28.0);
    let corner = ui.max_rect().right_top() + egui::vec2(-size.x - 10.0, 10.0);
    let button = if v.framing.style.enabled {
        tokens::accent_button(label)
    } else {
        egui::Button::new(label)
    };
    if ui
        .put(egui::Rect::from_min_size(corner, size), button)
        .clicked()
    {
        v.framing.open = true;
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
