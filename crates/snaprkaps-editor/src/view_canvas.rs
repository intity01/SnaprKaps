//! Keeping the window's canvas pixels and GPU tiles in step with the document.

use snaprkaps_annotate::canvas::{Canvas, Dirty};
use snaprkaps_annotate::Shape;

use super::View;
use crate::tiles::Tiles;

impl View {
    /// Draws the canvas into `rect` at `scale`, rendering it again first if the document
    /// changed. A text shape being edited is hidden: the text box shows it instead.
    pub fn paint_canvas(&mut self, painter: &egui::Painter, rect: egui::Rect, scale: f32) {
        let editing = self.text.as_ref().and_then(|t| t.index);
        let key = (self.ed.revision, editing);
        if self.rendered != Some(key) || self.canvas.is_none() {
            let mut shapes = self.ed.doc.shapes.clone();
            if let Some(i) = editing {
                if let Some(Shape::Text { text, .. }) = shapes.get_mut(i) {
                    text.clear();
                }
            }
            let fonts = self.fonts.as_deref();
            // Only the shapes added on top are drawn, and only their area is uploaded.
            let dirty = match &mut self.cpu {
                Some(c) => c.update(&self.base, &shapes, fonts),
                None => {
                    self.cpu = Some(Canvas::new(&self.base, &shapes, fonts));
                    Dirty::All
                }
            };
            let cpu = self.cpu.as_ref().expect("set just above");
            match &mut self.canvas {
                Some(t) => t.update(cpu, dirty),
                None => self.canvas = Some(Tiles::new(&self.ctx, cpu)),
            }
            self.rendered = Some(key);
        }
        if let Some(t) = &self.canvas {
            t.paint(painter, rect, scale);
        }
    }
}
