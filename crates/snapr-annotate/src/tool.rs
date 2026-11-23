//! What the pointer does in the editor: draw a new shape, select and move one, or crop.
//! Pure logic in image pixel coordinates, so every gesture is testable without a window.

use crate::doc::{Doc, History};
use crate::shape::{Pt, RectF, Rgba, Shape, Style};

/// Undo steps kept per editor window (R5 asks for at least 200).
pub const UNDO_LIMIT: usize = 500;

use crate::kind::big_enough;
pub use crate::kind::{Gesture, Tool};

#[derive(Clone, Debug, PartialEq)]
enum Drag {
    New { start: Pt, shape: Shape },
    Move { index: usize, last: Pt, moved: bool },
    Crop { start: Pt, now: Pt },
}

/// The editor's document, history and pointer state.
#[derive(Debug)]
pub struct Editor {
    pub doc: Doc,
    pub history: History,
    pub tool: Tool,
    pub color: Rgba,
    pub width: f32,
    pub selected: Option<usize>,
    /// Bumped on every document change, so the canvas knows when to render again.
    pub revision: u64,
    drag: Option<Drag>,
}

/// Translucency of the highlighter (40 %).
const HIGHLIGHT_ALPHA: u8 = 102;
/// How close (in image pixels) a press must be to a shape to grab it.
pub const HIT_TOLERANCE: f32 = 4.0;

impl Editor {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            doc: Doc::new(width, height),
            history: History::new(UNDO_LIMIT),
            tool: Tool::Arrow,
            color: Rgba::RED,
            width: 4.0,
            selected: None,
            revision: 0,
            drag: None,
        }
    }

    fn style(&self) -> Style {
        Style {
            color: self.color,
            width: self.width,
        }
    }

    fn changed(&mut self) {
        self.revision += 1;
    }

    /// Records the current state for undo; call just before a change.
    fn record(&mut self) {
        self.history.record(&self.doc);
    }

    pub fn press(&mut self, p: Pt, double_click: bool) -> Option<Gesture> {
        // Only Select grabs shapes: drawing tools always draw, so a new stroke that starts
        // on the previous one does not drag it away. The new shape is still selected, so a
        // colour or width change right after drawing applies to it.
        let hit = self.doc.hit(p, HIT_TOLERANCE);
        let style = self.style();
        let shape = match self.tool {
            Tool::Select => {
                self.selected = None;
                return hit.and_then(|i| self.grab(i, p, double_click));
            }
            Tool::Crop => {
                self.drag = Some(Drag::Crop { start: p, now: p });
                return None;
            }
            Tool::Text => return Some(Gesture::PlaceText(p)),
            Tool::Step => {
                let shape = Shape::Step {
                    center: p,
                    number: self.doc.next_step(),
                    radius: (self.width * 4.0).clamp(8.0, 80.0),
                    color: self.color,
                };
                self.add(shape);
                return None;
            }
            Tool::Arrow => Shape::Arrow {
                from: p,
                to: p,
                style,
            },
            Tool::Rect => Shape::Rect {
                rect: RectF::from_points(p, p),
                style,
            },
            Tool::Pen => Shape::Pen {
                points: vec![p],
                style,
            },
            Tool::Highlight => Shape::Highlight {
                points: vec![p],
                style: Style {
                    color: Rgba(style.color.0, style.color.1, style.color.2, HIGHLIGHT_ALPHA),
                    width: (style.width * 4.0).max(12.0),
                },
            },
            Tool::Blur => Shape::Blur {
                rect: RectF::from_points(p, p),
            },
            Tool::Pixelate => Shape::Pixelate {
                rect: RectF::from_points(p, p),
            },
        };
        self.selected = None;
        self.drag = Some(Drag::New { start: p, shape });
        None
    }

    fn grab(&mut self, index: usize, p: Pt, double_click: bool) -> Option<Gesture> {
        self.selected = Some(index);
        if double_click && matches!(self.doc.shapes[index], Shape::Text { .. }) {
            return Some(Gesture::EditText(index));
        }
        self.drag = Some(Drag::Move {
            index,
            last: p,
            moved: false,
        });
        None
    }

    pub fn drag_to(&mut self, p: Pt) {
        let mut moved_now = None;
        match &mut self.drag {
            None => {}
            Some(Drag::New { start, shape }) => match shape {
                Shape::Arrow { to, .. } => *to = p,
                Shape::Rect { rect, .. } | Shape::Blur { rect } | Shape::Pixelate { rect } => {
                    *rect = RectF::from_points(*start, p)
                }
                Shape::Pen { points, .. } | Shape::Highlight { points, .. }
                    if points.last().is_none_or(|l| l.dist(p) >= 1.0) =>
                {
                    points.push(p)
                }
                _ => {}
            },
            Some(Drag::Move { index, last, moved }) => {
                let (dx, dy) = (p.x - last.x, p.y - last.y);
                if dx != 0.0 || dy != 0.0 {
                    moved_now = Some((*index, dx, dy, !*moved));
                    *moved = true;
                    *last = p;
                }
            }
            Some(Drag::Crop { now, .. }) => *now = p,
        }
        if let Some((index, dx, dy, first)) = moved_now {
            if first {
                self.record();
            }
            self.doc.shapes[index].translate(dx, dy);
            self.changed();
        }
    }

    pub fn release(&mut self, p: Pt) {
        self.drag_to(p);
        match self.drag.take() {
            Some(Drag::New { shape, .. }) if big_enough(&shape) => self.add(shape),
            Some(Drag::Crop { start, now }) => {
                let rect = RectF::from_points(start, now);
                if !rect.is_empty() && rect.to_pixels(self.doc.width, self.doc.height).is_some() {
                    self.record();
                    self.doc.crop = Some(rect);
                    self.changed();
                }
            }
            _ => {}
        }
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
            Some(Drag::Crop { start, now }) => Some(RectF::from_points(start, now)),
            _ => None,
        }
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

    pub fn clear_crop(&mut self) {
        if self.doc.crop.is_some() {
            self.record();
            self.doc.crop = None;
            self.changed();
        }
    }

    pub fn undo(&mut self) -> bool {
        self.drag = None;
        let done = self.history.undo(&mut self.doc);
        self.after_history(done)
    }

    pub fn redo(&mut self) -> bool {
        self.drag = None;
        let done = self.history.redo(&mut self.doc);
        self.after_history(done)
    }

    fn after_history(&mut self, done: bool) -> bool {
        if done {
            self.selected = None;
            self.changed();
        }
        done
    }
}

#[cfg(test)]
#[path = "tool_tests.rs"]
mod tests;
