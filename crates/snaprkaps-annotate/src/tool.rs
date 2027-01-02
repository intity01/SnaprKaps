//! What the pointer does in the editor: grab a shape or a handle with any tool, draw a new
//! shape on empty space, or crop. Pure logic in image pixel coordinates, so every gesture is
//! testable without a window.

use snaprkaps_core::Ratio;

use crate::doc::{Doc, History};
use crate::handles::{self, Handle};
use crate::shape::{Pt, RectF, Rgba, Shape, Style};

/// Undo steps kept per editor window (R5 asks for at least 200).
pub const UNDO_LIMIT: usize = 500;

use crate::kind::big_enough;
pub use crate::kind::{Gesture, Tool};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Drag {
    New {
        start: Pt,
        shape: Shape,
    },
    Move {
        index: usize,
        last: Pt,
        moved: bool,
    },
    Resize {
        index: usize,
        handle: Handle,
        original: Shape,
        moved: bool,
    },
    Crop {
        start: Pt,
        now: Pt,
    },
    CropResize {
        handle: Handle,
        original: RectF,
        moved: bool,
    },
}

/// What is under the pointer, for the cursor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hover {
    Handle(Handle),
    Shape,
}

/// The editor's document, history and pointer state.
#[derive(Debug)]
pub struct Editor {
    pub doc: Doc,
    pub history: History,
    pub tool: Tool,
    pub color: Rgba,
    pub width: f32,
    /// The ratio the user holds the crop to.
    pub ratio: Ratio,
    pub selected: Option<usize>,
    /// Bumped on every document change, so the canvas knows when to render again.
    pub revision: u64,
    pub(crate) drag: Option<Drag>,
}

/// Translucency of the highlighter (40 %).
const HIGHLIGHT_ALPHA: u8 = 102;
/// How close (in image pixels) a press must be to a shape to grab it, at 100 % zoom.
pub const HIT_TOLERANCE: f32 = 4.0;

impl Editor {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            doc: Doc::new(width, height),
            history: History::new(UNDO_LIMIT),
            tool: Tool::Arrow,
            color: Rgba::RED,
            width: 4.0,
            ratio: Ratio::Free,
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

    pub fn press(&mut self, p: Pt, double_click: bool) -> Option<Gesture> {
        self.press_within(p, double_click, HIT_TOLERANCE)
    }

    /// A press with any tool: on a handle of the selection it resizes, on a shape it selects
    /// and moves it (a double-click on text edits it), on empty space it draws. The crop tool
    /// does not grab shapes, so a crop can be dragged across them. `tol` is in image pixels.
    pub fn press_within(&mut self, p: Pt, double_click: bool, tol: f32) -> Option<Gesture> {
        let reach = tol * 1.5;
        let cropping = self.tool == Tool::Crop;
        if let Some(i) = self
            .selected
            .filter(|i| !cropping && *i < self.doc.shapes.len())
        {
            let original = self.doc.shapes[i].clone();
            if let Some(handle) = handles::hit(&handles::of_shape(&original), p, reach) {
                self.drag = Some(Drag::Resize {
                    index: i,
                    handle,
                    original,
                    moved: false,
                });
                return None;
            }
        }
        if self.tool == Tool::Crop {
            if let Some(original) = self.crop_frame() {
                if let Some(handle) = handles::hit(&handles::of_rect(original), p, reach) {
                    self.drag = Some(Drag::CropResize {
                        handle,
                        original,
                        moved: false,
                    });
                    return None;
                }
            }
        } else if let Some(i) = self.doc.hit(p, tol) {
            return self.grab(i, p, double_click);
        }
        self.selected = None;
        self.start_new(p)
    }

    fn start_new(&mut self, p: Pt) -> Option<Gesture> {
        let style = self.style();
        let shape = match self.tool {
            Tool::Select => return None,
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
        enum Change {
            Translate(usize, f32, f32),
            Set(usize, Shape),
            Crop(RectF),
        }
        let mut change = None;
        let mut first = false;
        let resized = match self.drag {
            Some(Drag::CropResize {
                handle, original, ..
            }) => self.resized_crop(original, handle, p),
            _ => RectF::default(),
        };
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
                    change = Some(Change::Translate(*index, dx, dy));
                    first = !std::mem::replace(moved, true);
                    *last = p;
                }
            }
            Some(Drag::Resize {
                index,
                handle,
                original,
                moved,
            }) => {
                let s = handles::drag_shape(original, *handle, p);
                if self.doc.shapes.get(*index) != Some(&s) {
                    change = Some(Change::Set(*index, s));
                    first = !std::mem::replace(moved, true);
                }
            }
            Some(Drag::Crop { now, .. }) => *now = p,
            Some(Drag::CropResize {
                moved, original, ..
            }) if !resized.is_empty() && self.doc.crop.unwrap_or(*original) != resized => {
                change = Some(Change::Crop(resized));
                first = !std::mem::replace(moved, true);
            }
            Some(Drag::CropResize { .. }) => {}
        }
        let Some(change) = change else { return };
        if first {
            self.record();
        }
        match change {
            Change::Translate(i, dx, dy) => self.doc.shapes[i].translate(dx, dy),
            Change::Set(i, s) => self.doc.shapes[i] = s,
            Change::Crop(r) => self.doc.crop = Some(r),
        }
        self.changed();
    }

    pub fn release(&mut self, p: Pt) {
        self.drag_to(p);
        match self.drag.take() {
            Some(Drag::New { shape, .. }) if big_enough(&shape) => self.add(shape),
            Some(Drag::Crop { start, now }) => {
                let rect = self.dragged_crop(start, now);
                if !rect.is_empty() && rect.to_pixels(self.doc.width, self.doc.height).is_some() {
                    self.record();
                    self.doc.crop = Some(rect);
                    self.changed();
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
#[path = "tool_tests.rs"]
mod tests;
