//! SnaprKaps's settings file, shortcut rules, start-with-Windows logic and auto-save, kept free of
//! Win32 so all rules and TOML updates can be tested headless.

#![forbid(unsafe_code)]

pub mod autosave;
mod bar_options;
pub mod channel;
mod defaults;
pub mod files;
pub mod hotkey;
mod labels;
pub mod legacy;
pub mod log_policy;
mod parse;
mod parse_sections;
#[cfg(test)]
mod parse_tests;
pub mod rebind;
#[cfg(test)]
mod rebind_tests;
mod record_devices;
mod record_options;
mod record_picks;
pub mod schema;
pub mod shortcut_rules;
pub mod startup;
pub mod writer;
#[cfg(test)]
mod writer_tests;

pub use autosave::{unique_name, Saver};
pub use bar_options::{BarOptions, BAR_APP_CHOICES};
pub use defaults::{commented_defaults_toml, write_commented_defaults_if_missing};
pub use files::write_atomic;
pub use hotkey::{
    Hotkey, KeyScope, DEFAULT_FULLSCREEN, DEFAULT_LAST_EDITOR, DEFAULT_RECORD, DEFAULT_REPEAT,
};
pub use labels::{field_label, qualified_label};
pub use parse::{load, parse};
pub use record_devices::{
    format_record_devices, load_record_devices, parse_record_devices, save_record_devices,
    RecordDevices,
};
pub use record_options::{
    NoticeClick, RecordOptions, COUNTDOWN_CHOICES, GIF_FPS, MP4_FPS, RECORD_SIZES,
};
pub use record_picks::{
    format_record_picks, load_record_picks, parse_record_picks, save_record_picks, RecordPicks,
};
pub use schema::{
    BarShortcuts, EditorShortcuts, FrameAspect, FrameBg, FrameSettings, DEFAULT_GRADIENT,
    DEFAULT_WALLPAPER_BLUR, GRADIENT_PRESETS, MAX_WALLPAPER_BLUR, SCHEMA_KEYS,
};
pub use shortcut_rules::{
    global_entries, issue_message, printscreen_advisory, validate_all, windows_reserved,
    ShortcutIssue, ShortcutIssueKind,
};
pub use startup::{
    can_toggle, choose_kind, is_checked, needs_system_settings_link, status_text, StartupKind,
    StartupState, RUN_REG_PATH, RUN_VALUE_NAME, STARTUP_TASK_ID,
};
pub use writer::{
    describe_error, fingerprint, readable, save_file, update_toml, validate_for_save,
    FileFingerprint, WriteOutcome,
};
pub use writer::{CORNER_RANGE, PADDING_RANGE, SHADOW_RANGE, WALLPAPER_BLUR_RANGE, WIDTH_RANGE};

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
    pub hotkey_fullscreen: Option<Hotkey>,
    pub hotkey_repeat: Option<Hotkey>,
    pub hotkey_last_editor: Option<Hotkey>,
    pub hotkey_record: Option<Hotkey>,
    /// Editor colours, RGBA; the first one is selected when an editor opens.
    pub palette: Vec<[u8; 4]>,
    /// Starting stroke width in image pixels.
    pub width: f32,
    pub autosave: bool,
    /// Where auto-save writes; `None` = the caller's default (Pictures\SnaprKaps).
    pub autosave_folder: Option<PathBuf>,
    pub pinned_apps: Vec<String>,
    /// Take PrintScreen and Win+Shift+S (and the Alt and Win forms of PrintScreen) from
    /// Windows while SnaprKaps runs.
    pub replace_windows_keys: bool,
    pub bar_keys: BarShortcuts,
    pub bar: BarOptions,
    pub editor_keys: EditorShortcuts,
    pub frame: FrameSettings,
    pub record: RecordOptions,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: Hotkey::default(),
            hotkey_fullscreen: Some(DEFAULT_FULLSCREEN),
            hotkey_repeat: Some(DEFAULT_REPEAT),
            hotkey_last_editor: Some(DEFAULT_LAST_EDITOR),
            hotkey_record: Some(DEFAULT_RECORD),
            palette: DEFAULT_PALETTE.to_vec(),
            width: DEFAULT_WIDTH,
            autosave: false,
            autosave_folder: None,
            pinned_apps: Vec::new(),
            replace_windows_keys: false,
            bar_keys: BarShortcuts::default(),
            bar: BarOptions::default(),
            editor_keys: EditorShortcuts::default(),
            frame: FrameSettings::default(),
            record: RecordOptions::default(),
        }
    }
}
