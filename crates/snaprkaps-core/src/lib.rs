//! Platform-free logic for SnaprKaps.
//!
//! Everything here works in **physical pixels** in virtual-desktop coordinates, the space a
//! per-monitor-DPI-aware (v2) process sees. Nothing here calls the OS, so it builds and tests on
//! any platform and holds no `unsafe` code.

#![forbid(unsafe_code)]

pub mod a2;
pub mod apps_list;
pub mod bar;
pub mod capture_keys;
pub mod cut;
pub mod dib;
pub mod geometry;
pub mod glass;
pub mod glass_icon;
pub mod image;
pub mod monitor;
mod ocr_blocks;
mod ocr_columns;
pub mod ocr_layout;
mod ocr_text;
pub mod selection;
pub mod window_filter;

pub use cut::{Cut, Ratio};
pub use geometry::{Point, Rect};
pub use monitor::{Desktop, Monitor};
pub use ocr_layout::{layout_ocr, OcrWord};
pub use ocr_text::is_spaceless_language;
pub use selection::{CaptureMode, PickKind, Selection, SelectionEvent, SelectionOutcome};
