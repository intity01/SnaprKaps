//! Editing commands on the editor (adding, replacing and deleting shapes, style changes,
//! uncrop, undo and redo) and what the UI asks it (handles, hover, previews).

use snaprkaps_core::Ratio;

use crate::handles::{self, Handle};
use crate::mask::Mask;
use crate::shape::{Pt, RectF, Rgba, Shape};
use crate::tool::{Drag, Editor, Hover, Tool};

impl Editor {
    pub(crate) fn changed(&mut self) {
        self.revision += 1;
    }

    /// Records the current state for undo; call just before a change.
    pub(crate) fn record(&mut self) {
        self.doc.held = self.ratio;
        self.history.record(&self.doc);
    }

    pub fn add(&mut self, shape: Shape) {
        self.record();
        self.doc.shapes.push(shape);
        self.selected = Some(self.doc.shapes.len() - 1);
        self.changed();
    }

    /// Replaces a shape (a text edit); an empty text deletes it.
    pub fn replace(&mut self, index: usize, shape: Shape) {
        if self.doc.shapes.get(index) == Some(&shape) {
            return;
        }
        self.record();
        match shape {
            Shape::Text { ref text, .. } if text.trim().is_empty() => {
                self.doc.shapes.remove(index);
                self.selected = None;
            }
            s => self.doc.shapes[index] = s,
        }
        self.changed();
    }

    pub fn delete_selected(&mut self) {
        if let Some(i) = self.selected.take() {
            self.record();
            self.doc.shapes.remove(i);
            self.changed();
        }
    }

    /// Sets the colour for new shapes and recolours the selected one.
    pub fn set_color(&mut self, c: Rgba) {
        self.color = c;
        self.edit_selected(|s| s.set_color(c));
    }

    /// Sets the stroke width for new shapes and for the selected one.
    pub fn set_width(&mut self, w: f32) {
        self.width = w;
        self.edit_selected(|s| s.set_width(w));
    }

    fn edit_selected(&mut self, f: impl FnOnce(&mut Shape)) {
        let Some(i) = self.selected else { return };
        let mut s = self.doc.shapes[i].clone();
        f(&mut s);
        if s != self.doc.shapes[i] {
            self.record();
            self.doc.shapes[i] = s;
            self.changed();
        }
    }

    /// Shows the whole picture again, with straight edges.
    pub fn clear_crop(&mut self) {
        if self.doc.crop.is_some() || self.doc.mask != Mask::default() {
            self.record();
            self.doc.crop = None;
            self.doc.mask = Mask::default();
            self.ratio = Ratio::Free;
            self.changed();
        }
    }

    pub fn undo(&mut self) -> bool {
        self.drag = None;
        self.doc.held = self.ratio;
        let done = self.history.undo(&mut self.doc);
        self.after_history(done)
    }

    pub fn redo(&mut self) -> bool {
        self.drag = None;
        self.doc.held = self.ratio;
        let done = self.history.redo(&mut self.doc);
        self.after_history(done)
    }

    fn after_history(&mut self, done: bool) -> bool {
        if done {
            self.ratio = self.doc.held;
            self.selected = None;
            self.changed();
        }
        done
    }

    /// The handles to draw: the crop's while cropping, otherwise the selected shape's.
    pub fn handles(&self) -> Vec<(Handle, Pt)> {
        if self.tool == Tool::Crop {
            return self.crop_frame().map(handles::of_rect).unwrap_or_default();
        }
        self.selected
            .and_then(|i| self.doc.shapes.get(i))
            .map(handles::of_shape)
            .unwrap_or_default()
    }

    /// What a press at `p` would grab.
    pub fn hover(&self, p: Pt, tol: f32) -> Option<Hover> {
        if let Some(h) = handles::hit(&self.handles(), p, tol * 1.5) {
            return Some(Hover::Handle(h));
        }
        (self.tool != Tool::Crop && self.doc.hit(p, tol).is_some()).then_some(Hover::Shape)
    }

    /// The shape being drawn right now (not in the document yet), for the live preview.
    pub fn preview(&self) -> Option<&Shape> {
        match &self.drag {
            Some(Drag::New { shape, .. }) => Some(shape),
            _ => None,
        }
    }

    /// The crop rectangle being dragged right now.
    pub fn crop_preview(&self) -> Option<RectF> {
        match self.drag {
            Some(Drag::Crop { start, now }) => Some(self.dragged_crop(start, now)),
            _ => None,
        }
    }
}
