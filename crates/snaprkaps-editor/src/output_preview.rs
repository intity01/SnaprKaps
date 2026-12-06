//! Full-resolution Output Preview inside the editor so users can inspect the exact final
//! exported picture (annotations, crop, frame, and dimensions) before Copy or Save.

use egui::{CursorIcon, Margin, PointerButton, RichText, Sense, Stroke};
use snaprkaps_annotate::frame::{self, FrameAspect, FrameSettings};
use snaprkaps_annotate::shape::Pt;
use snaprkaps_annotate::{Doc, Image, Zoom};

use crate::tiles::Tiles;
use crate::view::View;
use crate::{frame_panel, icons, nav, paint, tokens, toolbar};

struct FullCache {
    revision: u64,
    style: FrameSettings,
    size: (u32, u32),
    tiles: Tiles,
}

/// Full-resolution preview state owned by [`crate::frame_panel::Framing`].
pub struct OutputPreview {
    pub inspecting: bool,
    pub zoom: Zoom,
    pub pan: Option<PointerButton>,
    full: Option<FullCache>,
}

impl OutputPreview {
    pub fn new() -> Self {
        Self {
            inspecting: false,
            zoom: Zoom::new((1, 1)),
            pan: None,
            full: None,
        }
    }

    pub fn enter(&mut self) {
        self.inspecting = true;
    }

    pub fn exit(&mut self) {
        self.inspecting = false;
        self.pan = None;
        self.full = None;
    }

    pub fn is_stale(&self, revision: u64, style: &FrameSettings) -> bool {
        match &self.full {
            None => true,
            Some(c) => c.revision != revision || c.style != *style,
        }
    }

    pub fn update(
        &mut self,
        ctx: &egui::Context,
        revision: u64,
        style: &FrameSettings,
        img: &Image,
    ) {
        let new_size = (img.width, img.height);
        self.sync_zoom_for_size(new_size);
        let tiles = Tiles::from_image(ctx, img);
        self.full = Some(FullCache {
            revision,
            style: style.clone(),
            size: new_size,
            tiles,
        });
    }

    fn sync_zoom_for_size(&mut self, new_size: (u32, u32)) {
        if self.full.as_ref().is_none_or(|c| c.size != new_size) {
            self.zoom = Zoom::new(new_size);
            self.pan = None;
        }
    }

    pub fn tiles(&self) -> Option<(&Tiles, (u32, u32))> {
        self.full.as_ref().map(|c| (&c.tiles, c.size))
    }
}

/// Exact pixel dimensions `(width, height)` that `doc` + `style` will produce on export.
pub fn output_dimensions(doc: &Doc, style: &FrameSettings) -> (u32, u32) {
    let (_, _, w, h) = doc.output_rect();
    if !style.enabled {
        return (w, h);
    }
    let laid = frame::layout(w, h, style);
    (laid.width, laid.height)
}

pub fn active_zoom(v: &View) -> &Zoom {
    if v.framing.is_inspecting() {
        &v.framing.preview.zoom
    } else {
        &v.zoom
    }
}

pub fn active_zoom_mut(v: &mut View) -> &mut Zoom {
    if v.framing.is_inspecting() {
        &mut v.framing.preview.zoom
    } else {
        &mut v.zoom
    }
}

pub fn enter(v: &mut View) {
    crate::canvas::commit_text(v);
    v.framing.preview.enter();
}

pub fn show(v: &mut View, ui: &mut egui::Ui) {
    frame_panel::ensure_rendered(v, ui.ctx(), false, false, true);
    let thai = toolbar::names().thai;
    let out_size = output_dimensions(&v.ed.doc, &v.framing.style);
    let base_size = (v.base.width, v.base.height);

    egui::Frame::new()
        .fill(tokens::RAISED)
        .stroke(Stroke::new(1.0_f32, tokens::LINE))
        .inner_margin(Margin::symmetric(12, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (icon_r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                icons::eye(ui.painter(), icon_r, tokens::ACCENT);
                if out_size != base_size {
                    ui.label(
                        RichText::new(format!("{}×{} →", base_size.0, base_size.1))
                            .monospace()
                            .color(tokens::MUTED),
                    );
                }
                ui.label(
                    RichText::new(format!("{} × {} px", out_size.0, out_size.1))
                        .monospace()
                        .color(tokens::TEXT),
                );
                if v.framing.style.enabled && v.framing.style.aspect != FrameAspect::Auto {
                    ui.label(
                        RichText::new(format!("· {}", v.framing.style.aspect.as_str()))
                            .monospace()
                            .color(tokens::TEXT_2),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let back_tip = if thai {
                        "กลับไปแก้ไข (Esc)"
                    } else {
                        "Back to edit (Esc)"
                    };
                    if icons::icon_button(ui, egui::vec2(32.0, 28.0), true, icons::back)
                        .on_hover_text(back_tip)
                        .clicked()
                    {
                        v.framing.exit_preview();
                        ui.ctx().request_repaint();
                    }
                    let zoom = &mut v.framing.preview.zoom;
                    let can_100 = zoom.fit && zoom.scale < 0.999;
                    let zoom_tip = if can_100 {
                        if thai {
                            "ขนาดจริง 100% (Ctrl+1)"
                        } else {
                            "Actual size 100% (Ctrl+1)"
                        }
                    } else if thai {
                        "พอดีหน้าต่าง (Ctrl+0)"
                    } else {
                        "Fit window (Ctrl+0)"
                    };
                    let clicked = if can_100 {
                        ui.add_sized([36.0, 28.0], egui::Button::new("1:1"))
                            .on_hover_text(zoom_tip)
                            .clicked()
                    } else {
                        icons::icon_button(ui, egui::vec2(32.0, 28.0), false, icons::fit)
                            .on_hover_text(zoom_tip)
                            .clicked()
                    };
                    if clicked {
                        if can_100 {
                            zoom.actual(v.viewport);
                        } else {
                            zoom.fit(v.viewport);
                        }
                    }
                    if !v.framing.open {
                        let frame_tip = if thai { "กรอบ" } else { "Frame" };
                        if icons::icon_button(
                            ui,
                            egui::vec2(32.0, 28.0),
                            v.framing.style.enabled,
                            icons::frame,
                        )
                        .on_hover_text(frame_tip)
                        .clicked()
                        {
                            v.framing.open = true;
                            ui.ctx().request_repaint();
                        }
                    }
                });
            });
        });

    let avail = ui.available_rect_before_wrap();
    let ppp = ui.ctx().pixels_per_point();
    v.viewport = nav::viewport(avail, ppp);
    let resp = ui.allocate_rect(avail, Sense::click_and_drag());
    let panning = nav::navigate_view(
        &mut v.framing.preview.zoom,
        &mut v.framing.preview.pan,
        v.viewport,
        ui,
        &resp,
        ppp,
        true,
    );
    if resp.double_clicked() {
        let zoom = &mut v.framing.preview.zoom;
        if (zoom.scale - 1.0).abs() > 0.01 {
            let anchor = resp.interact_pointer_pos().map_or_else(
                || Pt::new(avail.center().x * ppp, avail.center().y * ppp),
                |p| Pt::new(p.x * ppp, p.y * ppp),
            );
            zoom.zoom_to(v.viewport, anchor, 1.0);
        } else {
            zoom.fit(v.viewport);
        }
    }
    v.framing.preview.zoom.layout(v.viewport);
    let painter = ui.painter_at(avail);
    if let Some((tiles, size)) = v.framing.preview.tiles() {
        let m = nav::map_zoom(&v.framing.preview.zoom, v.viewport, size, ppp);
        tiles.paint(&painter, m.rect, m.scale);
        let overflows = size.0 as f32 * v.framing.preview.zoom.scale > v.viewport.width()
            || size.1 as f32 * v.framing.preview.zoom.scale > v.viewport.height();
        if resp.hovered() && !panning && overflows {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
    }
    if let Some((msg, _)) = &v.note {
        paint::note(&painter, avail, msg);
    }
}

#[cfg(test)]
#[path = "output_preview_tests.rs"]
mod tests;
