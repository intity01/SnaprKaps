//! Comment-only defaults file written when first-run setup is closed without saving.

use std::path::Path;

use crate::files::write_atomic;
use crate::parse_sections::format_frame_bg;
use crate::Settings;

/// Comment-only `settings.toml` listing all defaults so setup does not open again.
pub fn commented_defaults_toml() -> String {
    let d = Settings::default();
    let palette = d
        .palette
        .iter()
        .map(|[r, g, b, _]| format!("\"#{r:02X}{g:02X}{b:02X}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "# snapr settings (all defaults; uncomment any line to override)\n\
         # hotkey = \"{}\"\n\
         # hotkey_fullscreen = \"{}\"\n\
         # hotkey_repeat = \"{}\"\n\
         # hotkey_last_editor = \"{}\"\n\
         # palette = [{palette}]\n\
         # width = {}\n\
         # autosave = {}\n\
         # pinned_apps = []\n\
         # [bar]\n\
         # hint = {}\n\
         # dim_idle = {}\n\
         # merge_monitors = {}\n\
         # max_apps = {}\n\
         # position = \"{}\"\n\
         # animation = {}\n\
         # [frame]\n\
         # enabled = {}\n\
         # background = \"{}\"\n\
         # padding = {}\n\
         # corner_radius = {}\n\
         # shadow = {:.2}\n\
         # aspect = \"{}\"\n\
         # window_bar = {}\n",
        d.hotkey.label(),
        d.hotkey_fullscreen.map_or_else(String::new, |k| k.label()),
        d.hotkey_repeat.map_or_else(String::new, |k| k.label()),
        d.hotkey_last_editor.map_or_else(String::new, |k| k.label()),
        d.width,
        d.autosave,
        d.bar.hint,
        d.bar.dim_idle,
        d.bar.merge_monitors,
        d.bar.max_apps,
        d.bar.position(),
        d.bar.animation,
        d.frame.enabled,
        format_frame_bg(&d.frame.background),
        d.frame.padding,
        d.frame.corner_radius,
        d.frame.shadow,
        d.frame.aspect.as_str(),
        d.frame.window_bar,
    )
}

/// Writes the comment-only defaults file if no `settings.toml` exists yet.
pub fn write_commented_defaults_if_missing(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    // On a new computer %APPDATA%\snapr does not exist yet.
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("cannot create the folder: {e}"))?;
    }
    let text = commented_defaults_toml();
    write_atomic(path, text.as_bytes(), false).map_err(|e| format!("write failed: {e}"))
}
