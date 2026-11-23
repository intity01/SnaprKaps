//! snapr's settings file and auto-save, kept free of Win32 so both can be tested headless.
//!
//! The settings file is only ever read. A missing file means defaults; a bad field falls back
//! to its default on its own, and every problem is reported once, as text, to the caller.

#![forbid(unsafe_code)]

pub mod autosave;
pub mod files;
mod hotkey;
mod parse;

pub use autosave::{unique_name, Saver};
pub use files::write_atomic;
pub use hotkey::Hotkey;
pub use parse::{load, parse};

use std::path::PathBuf;

/// The editor's colours (RGBA) when the file does not set them.
pub const DEFAULT_PALETTE: [[u8; 4]; 8] = [
    [255, 59, 48, 255],
    [255, 159, 10, 255],
    [255, 214, 10, 255],
    [48, 209, 88, 255],
    [10, 132, 255, 255],
    [191, 90, 242, 255],
    [0, 0, 0, 255],
    [255, 255, 255, 255],
];
pub const DEFAULT_WIDTH: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub hotkey: Hotkey,
    /// Editor colours, RGBA; the first one is selected when an editor opens.
    pub palette: Vec<[u8; 4]>,
    /// Starting stroke width in image pixels.
    pub width: f32,
    pub autosave: bool,
    /// Where auto-save writes; `None` = the caller's default (Pictures\snapr).
    pub autosave_folder: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: Hotkey::default(),
            palette: DEFAULT_PALETTE.to_vec(),
            width: DEFAULT_WIDTH,
            autosave: false,
            autosave_folder: None,
        }
    }
}
