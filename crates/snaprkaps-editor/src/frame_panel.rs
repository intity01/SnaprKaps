//! One editor window's frame: the Frame panel with its live preview, and framing the picture
//! at Copy and Save. Shapes are always drawn on the capture, never on the frame.

use egui::UiBuilder;
use egui::{pos2, vec2, Align2, Id, Margin, Order, Rect, Sense, TextureHandle, TextureOptions};
use snaprkaps_annotate::frame::{FrameSettings, Framer};
use snaprkaps_annotate::{export, Image};
use snaprkaps_core::glass::{self, MENU_RADIUS};
use snaprkaps_core::glass_icon::Icon;

use crate::deck::Plan;
use crate::deck_plate::Wanted;
use crate::output_preview::{self, OutputPreview};
use crate::prefs_ui::fonts::semibold_font;
use crate::prefs_ui::glass::{self as pieces, solid};
use crate::view::View;
use crate::{frame_options, frame_preview};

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

/// The height with every option shown. A shorter panel hangs from the same top, so the switch
/// stays under the pointer when it is turned off and on.
const USUAL_H: f32 = 570.0;

/// From the panel's edge to its content.
const PAD: Margin = Margin {
    left: 16,
    right: 16,
    top: 14,
    bottom: 16,
};

/// The floating glass panel at the right, when it is open.
pub fn show(v: &mut View, ctx: &egui::Context, plan: &Plan) {
    if !v.framing.open {
        return;
    }
    let room = plan.panel;
    let high = match v.deck.panel_height {
        0.0 => room.height(),
        measured => measured.min(room.height()),
    };
    let top = (plan.canvas.center().y - high.max(USUAL_H) / 2.0).min(room.bottom() - high);
    let top = top.max(room.top()).round();
    let r = Rect::from_min_size(pos2(room.left(), top), vec2(room.width(), high));
    egui::Area::new(Id::new("frame-panel"))
        .order(Order::Middle)
        .fixed_pos(r.min)
        .show(ctx, |ui| {
            // Presses and the wheel stay on the panel.
            ui.allocate_rect(r, Sense::click_and_drag());
            let want = Wanted {
                name: "frame-panel",
                rect: r,
                radius: MENU_RADIUS,
                marks: &[],
            };
            v.plate(ui.painter(), &want);
            let inner = UiBuilder::new().max_rect(r - PAD);
            let content = ui.allocate_new_ui(inner, |ui| {
                let scroll = egui::ScrollArea::vertical().auto_shrink(false);
                let content = scroll.show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 9.0);
                    content(v, ui, r);
                });
                content.content_size.y
            });
            let wanted = content.inner.ceil() + PAD.sum().y;
            if (wanted - v.deck.panel_height).abs() > 0.5 {
                v.deck.panel_height = wanted;
                ctx.request_discard("the Frame panel's new height");
                ctx.request_repaint();
            }
        });
}

fn content(v: &mut View, ui: &mut egui::Ui, panel: Rect) {
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    let color = solid(glass::TEXT);
    let font = semibold_font(ui, 15.0);
    let at = head.left_center();
    ui.painter()
        .text(at, Align2::LEFT_CENTER, "Frame", font, color);
    let close = Rect::from_center_size(head.right_center() - vec2(8.0, 0.0), vec2(28.0, 28.0));
    let resp = ui.interact(close, Id::new("frame-close"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
    if resp.hovered() || resp.has_focus() {
        let light = egui::Color32::from_rgb(0x43, 0x42, 0x49);
        ui.painter().circle_filled(close.center(), 14.0, light);
    }
    pieces::icon(ui.painter(), close.center(), 16.0, Icon::Close, color);
    if resp.clicked() {
        v.framing.open = false;
    }
    frame_options::show(ui, v.hwnd, &mut v.framing.style);
    ui.add_space(2.0);
    small_result(v, ui, panel);
}

fn small_result(v: &mut View, ui: &mut egui::Ui, panel: Rect) {
    let active = v.framing.is_inspecting();
    let drawing = ui.input(|i| {
        let from = i.pointer.press_origin();
        i.pointer.any_down() && from.is_some_and(|p| !panel.contains(p))
    });
    ensure_rendered(v, ui.ctx(), drawing, true, active);
    if let Some((_, _, texture)) = &v.framing.shown {
        let tip = if active {
            "Back to edit (Esc)"
        } else {
            "Preview the result"
        };
        let resp = frame_options::small_result(ui, texture, active).on_hover_text(tip);
        if resp.clicked() {
            if active {
                v.framing.exit_preview();
            } else {
                output_preview::enter(v);
            }
            ui.ctx().request_repaint();
        }
    }
    let (w, h) = output_preview::output_dimensions(&v.ed.doc, &v.framing.style);
    let size = egui::RichText::new(format!("{w} × {h} px"));
    ui.vertical_centered(|ui| ui.label(size.size(13.0).color(solid(glass::TEXT_2))));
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
    let framed = snaprkaps_annotate::mask::on_checks(framed);
    if thumb_stale {
        let small = frame_preview::shrunk(&framed, PREVIEW_PIXELS);
        let texture = ctx.load_texture("frame-preview", small, TextureOptions::LINEAR);
        v.framing.shown = Some((revision, v.framing.style.clone(), texture));
    }
    if full_stale {
        v.framing
            .preview
            .update(ctx, revision, &v.framing.style, &framed);
        // It goes on screen at the start of a frame.
        ctx.request_repaint();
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
