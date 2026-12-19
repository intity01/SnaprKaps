//! Comment-only defaults file written when first-run setup is closed without saving.

use std::path::Path;

use crate::files::write_atomic;
use crate::hotkey::Hotkey;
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
    let mut keys = String::from("# [bar_keys]\n");
    let optional = d.bar_keys.optional_entries();
    let bar = d.bar_keys.entries().map(|(f, k)| (f, Some(k)));
    for (field, key) in bar.into_iter().chain(optional) {
        push_key(&mut keys, field, key);
    }
    keys.push_str("# [editor_keys]\n");
    for (field, key) in d.editor_keys.entries() {
        push_key(&mut keys, field, Some(key));
    }
    format!(
        "# SnaprKaps settings (all defaults; uncomment any line to override)\n\
         # hotkey = \"{}\"\n\
         # hotkey_fullscreen = \"{}\"\n\
         # hotkey_repeat = \"{}\"\n\
         # hotkey_last_editor = \"{}\"\n\
         # hotkey_record = \"{}\"\n\
         # palette = [{palette}]\n\
         # width = {}\n\
         # autosave = {}\n\
         # autosave_folder = \"C:/Users/you/Pictures/SnaprKaps\"  (default: Pictures\\SnaprKaps)\n\
         # pinned_apps = []\n\
         # replace_windows_keys = {}\n\
         {keys}\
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
         # wallpaper_blur = {}\n\
         # padding = {}\n\
         # corner_radius = {}\n\
         # shadow = {:.2}\n\
         # aspect = \"{}\"\n\
         # window_bar = {}\n\
         # [record]\n\
         # clips_folder = \"C:/Users/you/Videos/SnaprKaps\"  (default: Videos\\SnaprKaps)\n\
         # notice_click = \"{}\"\n\
         # countdown = {}\n\
         # system_audio = {}\n\
         # mic = {}\n",
        d.hotkey.label(),
        d.hotkey_fullscreen.map_or_else(String::new, |k| k.label()),
        d.hotkey_repeat.map_or_else(String::new, |k| k.label()),
        d.hotkey_last_editor.map_or_else(String::new, |k| k.label()),
        d.hotkey_record.map_or_else(String::new, |k| k.label()),
        d.width,
        d.autosave,
        d.replace_windows_keys,
        d.bar.hint,
        d.bar.dim_idle,
        d.bar.merge_monitors,
        d.bar.max_apps,
        d.bar.position(),
        d.bar.animation,
        d.frame.enabled,
        format_frame_bg(&d.frame.background),
        d.frame.wallpaper_blur,
        d.frame.padding,
        d.frame.corner_radius,
        d.frame.shadow,
        d.frame.aspect.as_str(),
        d.frame.window_bar,
        d.record.notice_click.as_str(),
        d.record.countdown_s,
        d.record.system_audio,
        d.record.mic,
    )
}

fn push_key(out: &mut String, field: &str, key: Option<Hotkey>) {
    let name = field.split_once('.').map_or(field, |(_, name)| name);
    let value = key.map_or_else(String::new, |k| k.label());
    out.push_str(&format!("# {name} = \"{value}\"\n"));
}

/// Writes the comment-only defaults file if no `settings.toml` exists yet.
pub fn write_commented_defaults_if_missing(path: &Path) -> Result<(), String> {
    if path.exists() {
        return Ok(());
    }
    // On a new computer %APPDATA%\SnaprKaps does not exist yet.
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("cannot create the folder: {e}"))?;
    }
    let text = commented_defaults_toml();
    write_atomic(path, text.as_bytes(), false).map_err(|e| format!("write failed: {e}"))
}
