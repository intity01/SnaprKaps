//! The editor tools, their keyboard shortcuts, and what a gesture leaves behind.

use crate::shape::{Pt, Shape};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Arrow,
    Rect,
    Pen,
    Highlight,
    Text,
    Step,
    Blur,
    Pixelate,
    Crop,
}

impl Tool {
    pub const ALL: [Tool; 10] = [
        Tool::Select,
        Tool::Arrow,
        Tool::Rect,
        Tool::Pen,
        Tool::Highlight,
        Tool::Text,
        Tool::Step,
        Tool::Blur,
        Tool::Pixelate,
        Tool::Crop,
    ];

    /// Single-letter shortcut.
    pub fn key(self) -> char {
        match self {
            Tool::Select => 'V',
            Tool::Arrow => 'A',
            Tool::Rect => 'R',
            Tool::Pen => 'P',
            Tool::Highlight => 'H',
            Tool::Text => 'T',
            Tool::Step => 'N',
            Tool::Blur => 'B',
            Tool::Pixelate => 'M',
            Tool::Crop => 'C',
        }
    }

    pub fn from_key(c: char) -> Option<Tool> {
        Tool::ALL
            .into_iter()
            .find(|t| t.key() == c.to_ascii_uppercase())
    }

    pub fn name(self) -> &'static str {
        match self {
            Tool::Select => "Select",
            Tool::Arrow => "Arrow",
            Tool::Rect => "Rectangle",
            Tool::Pen => "Pen",
            Tool::Highlight => "Highlighter",
            Tool::Text => "Text",
            Tool::Step => "Step number",
            Tool::Blur => "Blur",
            Tool::Pixelate => "Pixelate",
            Tool::Crop => "Crop",
        }
    }
}

/// What a finished gesture asks the UI to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesture {
    /// Open a text box at this point (a new text shape is not in the document until typed).
    PlaceText(Pt),
    /// Edit the text of the shape at this index (double-click with Select).
    EditText(usize),
}

/// A click without a drag leaves nothing for arrows and boxes; pen dots stay.
pub(crate) fn big_enough(s: &Shape) -> bool {
    match s {
        Shape::Arrow { from, to, .. } => from.dist(*to) >= 3.0,
        Shape::Rect { rect, .. } | Shape::Blur { rect } | Shape::Pixelate { rect } => {
            rect.width() >= 3.0 && rect.height() >= 3.0
        }
        _ => true,
    }
}
