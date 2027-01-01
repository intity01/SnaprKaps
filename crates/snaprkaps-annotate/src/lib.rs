//! Platform-free annotation model for SnaprKaps.
//!
//! Everything here works in image pixel coordinates and is tested without a window: the
//! shapes a user draws, undo/redo, the blur and pixelate effects, text layout, the final
//! export to a flat image, and PNG encoding.

#![forbid(unsafe_code)]

pub mod canvas;
mod cropping;
pub mod doc;
pub mod edit;
pub mod effects;
pub mod export;
pub mod formats;
pub mod frame;
pub mod handles;
pub mod image;
pub mod kind;
pub mod mask;
pub mod pdf;
pub mod png;
mod repaint;
pub mod shape;
pub mod text;
pub mod tool;
mod turn;
pub mod zoom;

pub use doc::{Doc, History};
pub use image::Image;
pub use mask::Mask;
pub use shape::{Pt, RectF, Rgba, Shape, Style};
pub use snaprkaps_core::{Cut, Ratio};
pub use text::Fonts;
pub use tool::{Editor, Gesture, Hover, Tool};
pub use zoom::Zoom;
