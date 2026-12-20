//! Full-resolution Output Preview inside the editor so users can inspect the exact final
//! exported picture (annotations, crop, frame, and dimensions) before Copy or Save.

use egui::{ColorImage, CursorIcon, PointerButton, Sense};
use snaprkaps_annotate::frame::{self, FrameSettings};
use snaprkaps_annotate::shape::Pt;
use snaprkaps_annotate::{Doc, Image, Zoom};

use crate::tiles::Tiles;
use crate::view::View;
use crate::{frame_panel, frame_preview, nav};

/// The glass sees the result shrunk to about this width.
const SMALL: u32 = 1024;

struct FullCache {
    revision: u64,
    style: FrameSettings,
    size: (u32, u32),
    tiles: Tiles,
    small: ColorImage,
}

/// Full-resolution preview state owned by [`crate::frame_panel::Framing`].
pub struct OutputPreview {
    pub inspecting: bool,
    pub zoom: Zoom,
    pub pan: Option<PointerButton>,
    full: Option<FullCache>,
    /// The result after a change, waiting for [`OutputPreview::show_next`].
    next: Option<FullCache>,
    /// How many results were rendered.
    made: u64,
}

impl OutputPreview {
    pub fn new() -> Self {
        Self {
            inspecting: false,
            zoom: Zoom::new((1, 1)),
            pan: None,
            full: None,
            next: None,
            made: 0,
        }
    }

    pub fn enter(&mut self) {
        self.inspecting = true;
    }

    pub fn exit(&mut self) {
        self.inspecting = false;
        self.pan = None;
        (self.full, self.next) = (None, None);
    }

    pub fn is_stale(&self, revision: u64, style: &FrameSettings) -> bool {
        match self.next.as_ref().or(self.full.as_ref()) {
            None => true,
            Some(c) => c.revision != revision || c.style != *style,
        }
    }

    /// Keeps a new result for [`OutputPreview::show_next`]. The one on screen stays as it is: its
    /// textures may already be part of the frame being drawn, and dropping them then makes the
    /// graphics card paint those tiles with whatever texture it used last.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        revision: u64,
        style: &FrameSettings,
        img: &Image,
    ) {
        self.next = Some(FullCache {
            revision,
            style: style.clone(),
            size: (img.width, img.height),
            tiles: Tiles::from_image(ctx, img),
            small: frame_preview::shrunk(img, SMALL),
        });
    }

    /// Puts the newest result on screen. Call before anything of it is painted.
    pub fn show_next(&mut self) {
        if let Some(next) = self.next.take() {
            self.sync_zoom_for_size(next.size);
            self.made += 1;
            self.full = Some(next);
        }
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

    /// The result as the glass sees it: which one it is, small, and its real size.
    pub fn small(&self) -> Option<(u64, &ColorImage, (u32, u32))> {
        self.full.as_ref().map(|c| (self.made, &c.small, c.size))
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

/// Shows the result on the whole canvas; `room` is the part no bar covers.
pub fn show(v: &mut View, ui: &mut egui::Ui, room: egui::Rect) {
    frame_panel::ensure_rendered(v, ui.ctx(), false, false, true);
    v.framing.preview.show_next();
    let avail = ui.available_rect_before_wrap();
    let ppp = ui.ctx().pixels_per_point();
    v.viewport = nav::viewport(room, ppp);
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
}

#[cfg(test)]
#[path = "output_preview_tests.rs"]
mod tests;
