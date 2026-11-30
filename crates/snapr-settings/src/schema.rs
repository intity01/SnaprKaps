//! Settings schema types for shortcuts, pinned apps and Recordly-style frames.

use std::path::PathBuf;

use crate::hotkey::{Hotkey, VK_DELETE, VK_ESCAPE, VK_TAB};

/// Every key in `settings.toml` (used to verify every setting has a UI control).
pub const SCHEMA_KEYS: &[&str] = &[
    "hotkey",
    "hotkey_fullscreen",
    "hotkey_repeat",
    "hotkey_last_editor",
    "palette",
    "width",
    "autosave",
    "autosave_folder",
    "pinned_apps",
    "bar_keys.region",
    "bar_keys.window",
    "bar_keys.fullscreen",
    "bar_keys.app_1",
    "bar_keys.app_2",
    "bar_keys.app_3",
    "bar_keys.app_4",
    "bar_keys.app_5",
    "bar_keys.app_6",
    "bar_keys.cancel",
    "bar_keys.hide",
    "bar.hint",
    "bar.dim_idle",
    "bar.merge_monitors",
    "bar.max_apps",
    "bar.position",
    "bar.animation",
    "editor_keys.select",
    "editor_keys.arrow",
    "editor_keys.rect",
    "editor_keys.pen",
    "editor_keys.highlighter",
    "editor_keys.text",
    "editor_keys.step",
    "editor_keys.blur",
    "editor_keys.pixelate",
    "editor_keys.crop",
    "editor_keys.undo",
    "editor_keys.redo",
    "editor_keys.copy",
    "editor_keys.save",
    "editor_keys.zoom_fit",
    "editor_keys.zoom_actual",
    "editor_keys.delete",
    "editor_keys.deselect",
    "frame.enabled",
    "frame.background",
    "frame.padding",
    "frame.corner_radius",
    "frame.shadow",
    "frame.aspect",
    "frame.window_bar",
];

/// Shortcuts inside the capture mode bar (not global; active while the overlay is open).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarShortcuts {
    pub region: Hotkey,
    pub window: Hotkey,
    pub fullscreen: Hotkey,
    pub apps: [Hotkey; 6],
    pub cancel: Hotkey,
    /// Hides or shows the bar during one capture.
    pub hide: Hotkey,
}

impl Default for BarShortcuts {
    fn default() -> Self {
        Self {
            region: Hotkey::plain(b'1' as u32),
            window: Hotkey::plain(b'2' as u32),
            fullscreen: Hotkey::plain(b'3' as u32),
            apps: [
                Hotkey::plain(b'4' as u32),
                Hotkey::plain(b'5' as u32),
                Hotkey::plain(b'6' as u32),
                Hotkey::plain(b'7' as u32),
                Hotkey::plain(b'8' as u32),
                Hotkey::plain(b'9' as u32),
            ],
            cancel: Hotkey::plain(VK_ESCAPE),
            hide: Hotkey::plain(VK_TAB),
        }
    }
}

impl BarShortcuts {
    pub fn entries(&self) -> [(&'static str, Hotkey); 11] {
        [
            ("bar_keys.region", self.region),
            ("bar_keys.window", self.window),
            ("bar_keys.fullscreen", self.fullscreen),
            ("bar_keys.app_1", self.apps[0]),
            ("bar_keys.app_2", self.apps[1]),
            ("bar_keys.app_3", self.apps[2]),
            ("bar_keys.app_4", self.apps[3]),
            ("bar_keys.app_5", self.apps[4]),
            ("bar_keys.app_6", self.apps[5]),
            ("bar_keys.cancel", self.cancel),
            ("bar_keys.hide", self.hide),
        ]
    }
}

/// Shortcuts inside the annotation editor window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorShortcuts {
    pub select: Hotkey,
    pub arrow: Hotkey,
    pub rect: Hotkey,
    pub pen: Hotkey,
    pub highlighter: Hotkey,
    pub text: Hotkey,
    pub step: Hotkey,
    pub blur: Hotkey,
    pub pixelate: Hotkey,
    pub crop: Hotkey,
    pub undo: Hotkey,
    pub redo: Hotkey,
    pub copy: Hotkey,
    pub save: Hotkey,
    pub zoom_fit: Hotkey,
    pub zoom_actual: Hotkey,
    pub delete: Hotkey,
    pub deselect: Hotkey,
}

impl Default for EditorShortcuts {
    fn default() -> Self {
        Self {
            select: Hotkey::plain(b'V' as u32),
            arrow: Hotkey::plain(b'A' as u32),
            rect: Hotkey::plain(b'R' as u32),
            pen: Hotkey::plain(b'P' as u32),
            highlighter: Hotkey::plain(b'H' as u32),
            text: Hotkey::plain(b'T' as u32),
            step: Hotkey::plain(b'N' as u32),
            blur: Hotkey::plain(b'B' as u32),
            pixelate: Hotkey::plain(b'M' as u32),
            crop: Hotkey::plain(b'C' as u32),
            undo: Hotkey::ctrl(b'Z'),
            redo: Hotkey::ctrl(b'Y'),
            copy: Hotkey::ctrl(b'C'),
            save: Hotkey::ctrl(b'S'),
            zoom_fit: Hotkey::ctrl(b'0'),
            zoom_actual: Hotkey::ctrl(b'1'),
            delete: Hotkey::plain(VK_DELETE),
            deselect: Hotkey::plain(VK_ESCAPE),
        }
    }
}

impl EditorShortcuts {
    pub fn entries(&self) -> [(&'static str, Hotkey); 18] {
        [
            ("editor_keys.select", self.select),
            ("editor_keys.arrow", self.arrow),
            ("editor_keys.rect", self.rect),
            ("editor_keys.pen", self.pen),
            ("editor_keys.highlighter", self.highlighter),
            ("editor_keys.text", self.text),
            ("editor_keys.step", self.step),
            ("editor_keys.blur", self.blur),
            ("editor_keys.pixelate", self.pixelate),
            ("editor_keys.crop", self.crop),
            ("editor_keys.undo", self.undo),
            ("editor_keys.redo", self.redo),
            ("editor_keys.copy", self.copy),
            ("editor_keys.save", self.save),
            ("editor_keys.zoom_fit", self.zoom_fit),
            ("editor_keys.zoom_actual", self.zoom_actual),
            ("editor_keys.delete", self.delete),
            ("editor_keys.deselect", self.deselect),
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameAspect {
    #[default]
    Auto,
    Ratio16x9,
    Ratio1x1,
    Ratio4x3,
}

impl FrameAspect {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Ratio16x9 => "16:9",
            Self::Ratio1x1 => "1:1",
            Self::Ratio4x3 => "4:3",
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        match text.trim().to_ascii_lowercase().as_str() {
            "auto" | "free" => Ok(Self::Auto),
            "16:9" => Ok(Self::Ratio16x9),
            "1:1" => Ok(Self::Ratio1x1),
            "4:3" => Ok(Self::Ratio4x3),
            other => Err(format!(
                "unknown aspect \"{other}\" (use auto, 16:9, 1:1, or 4:3)"
            )),
        }
    }
}

/// Built-in procedural gradients: `(id, start #RRGGBB, end #RRGGBB)`.
pub const GRADIENT_PRESETS: &[(&str, &str, &str)] = &[
    ("slate_dusk", "#1E2430", "#10141B"),
    ("graphite_mist", "#2B2D35", "#17181C"),
    ("midnight_steel", "#1A2636", "#11161E"),
    ("warm_charcoal", "#2F2B28", "#191716"),
    ("deep_pine", "#1B2B28", "#101917"),
    ("copper_dusk", "#352622", "#1A1413"),
    ("ash_linen", "#383B42", "#202227"),
];

pub const DEFAULT_GRADIENT: &str = "slate_dusk";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameBg {
    Solid([u8; 4]),
    Gradient(String),
    Image(PathBuf),
    Blur,
}

impl Default for FrameBg {
    fn default() -> Self {
        Self::Gradient(DEFAULT_GRADIENT.into())
    }
}

/// Recordly-style frame settings; reusable later for video (SNAPR-008).
#[derive(Clone, Debug, PartialEq)]
pub struct FrameSettings {
    pub enabled: bool,
    pub background: FrameBg,
    pub padding: u32,
    pub corner_radius: u32,
    pub shadow: f32,
    pub aspect: FrameAspect,
    pub window_bar: bool,
}

impl Default for FrameSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            background: FrameBg::default(),
            padding: 64,
            corner_radius: 12,
            shadow: 0.55,
            aspect: FrameAspect::Auto,
            window_bar: false,
        }
    }
}
