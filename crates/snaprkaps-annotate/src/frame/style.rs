//! The frame's style: one plain value, stored in `settings.toml` and not tied to still images.

use std::path::PathBuf;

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
pub const DEFAULT_WALLPAPER_BLUR: u32 = 6;
pub const MAX_WALLPAPER_BLUR: u32 = 24;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FrameBg {
    #[default]
    Wallpaper,
    Solid([u8; 4]),
    Gradient(String),
    Image(PathBuf),
    Blur,
}

/// Recordly-style frame settings; reusable later for video (SNAPR-008).
#[derive(Clone, Debug, PartialEq)]
pub struct FrameSettings {
    pub enabled: bool,
    pub background: FrameBg,
    pub wallpaper_blur: u32,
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
            wallpaper_blur: DEFAULT_WALLPAPER_BLUR,
            padding: 64,
            corner_radius: 12,
            shadow: 0.55,
            aspect: FrameAspect::Auto,
            window_bar: false,
        }
    }
}
