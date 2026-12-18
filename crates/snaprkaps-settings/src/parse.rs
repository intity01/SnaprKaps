//! Reading `settings.toml`. Each field is checked on its own: a bad one keeps its default and
//! adds a problem; the others still apply.

use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::bar_options::parse_bar;
use crate::parse_sections::{parse_bar_keys, parse_editor_keys, parse_frame};
use crate::record_options::parse_record;
use crate::{Hotkey, Settings};

const KNOWN: [&str; 16] = [
    "hotkey",
    "hotkey_fullscreen",
    "hotkey_repeat",
    "hotkey_last_editor",
    "hotkey_record",
    "palette",
    "width",
    "autosave",
    "autosave_folder",
    "pinned_apps",
    "replace_windows_keys",
    "bar_keys",
    "bar",
    "editor_keys",
    "frame",
    "record",
];

/// Reads `path`. A missing file is not a problem: it gives the defaults.
pub fn load(path: &Path) -> (Settings, Vec<String>) {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Settings::default(), Vec::new()),
        Err(e) => (
            Settings::default(),
            vec![format!("could not read {}: {e}", path.display())],
        ),
    }
}

/// Parses the file's text into settings plus a list of problems (empty when all is well).
pub fn parse(text: &str) -> (Settings, Vec<String>) {
    let mut s = Settings::default();
    let mut problems = Vec::new();
    // Windows tools (PowerShell, older Notepad) may start UTF-8 files with a byte-order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let table: Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            let first = e.to_string();
            let first = first.lines().next().unwrap_or("syntax error").trim();
            problems.push(format!(
                "the file is not valid TOML ({first}); using all defaults"
            ));
            return (s, problems);
        }
    };
    for key in table.keys().filter(|k| !KNOWN.contains(&k.as_str())) {
        problems.push(format!("unknown setting \"{key}\" (ignored)"));
    }
    parse_top_fields(&table, &mut s, &mut problems);
    if let Some(v) = table.get("bar_keys") {
        match v.as_table() {
            Some(t) => parse_bar_keys(t, &mut s.bar_keys, &mut problems),
            None => {
                problems.push("bar_keys: expected a [bar_keys] table; using the default".into())
            }
        }
    }
    if let Some(v) = table.get("bar") {
        match v.as_table() {
            Some(t) => parse_bar(t, &mut s.bar, &mut problems),
            None => problems.push("bar: expected a [bar] table; using the default".into()),
        }
    }
    if let Some(v) = table.get("editor_keys") {
        match v.as_table() {
            Some(t) => parse_editor_keys(t, &mut s.editor_keys, &mut problems),
            None => problems
                .push("editor_keys: expected an [editor_keys] table; using the default".into()),
        }
    }
    if let Some(v) = table.get("frame") {
        match v.as_table() {
            Some(t) => parse_frame(t, &mut s.frame, &mut problems),
            None => problems.push("frame: expected a [frame] table; using the default".into()),
        }
    }
    if let Some(v) = table.get("record") {
        match v.as_table() {
            Some(t) => parse_record(t, &mut s.record, &mut problems),
            None => problems.push("record: expected a [record] table; using the default".into()),
        }
    } else {
        // Files from before [record] kept clips in the auto-save folder: they stay there. The
        // first save writes [record], so from then on the two folders are apart.
        s.record.clips_folder = s.autosave_folder.clone();
    }
    (s, problems)
}

fn parse_top_fields(table: &Table, s: &mut Settings, problems: &mut Vec<String>) {
    let mut field = |name: &str, f: &mut dyn FnMut(&Value) -> Result<(), String>| {
        if let Some(v) = table.get(name) {
            if let Err(e) = f(v) {
                problems.push(format!("{name}: {e}; using the default"));
            }
        }
    };
    field("hotkey", &mut |v| {
        s.hotkey = Hotkey::parse(v.as_str().ok_or("expected text like \"Ctrl+Alt+S\"")?)?;
        Ok(())
    });
    field("hotkey_fullscreen", &mut |v| {
        s.hotkey_fullscreen = optional_hotkey(v)?;
        Ok(())
    });
    field("hotkey_repeat", &mut |v| {
        s.hotkey_repeat = optional_hotkey(v)?;
        Ok(())
    });
    field("hotkey_last_editor", &mut |v| {
        s.hotkey_last_editor = optional_hotkey(v)?;
        Ok(())
    });
    field("hotkey_record", &mut |v| {
        s.hotkey_record = optional_hotkey(v)?;
        Ok(())
    });
    field("palette", &mut |v| {
        s.palette = palette(v)?;
        Ok(())
    });
    field("width", &mut |v| {
        let w = v
            .as_float()
            .or_else(|| v.as_integer().map(|i| i as f64))
            .ok_or("expected a number")?;
        if !w.is_finite() || !(1.0..=64.0).contains(&w) {
            return Err(format!("{w} is outside 1–64"));
        }
        s.width = w as f32;
        Ok(())
    });
    field("replace_windows_keys", &mut |v| {
        s.replace_windows_keys = v.as_bool().ok_or("expected true or false")?;
        Ok(())
    });
    field("autosave", &mut |v| {
        s.autosave = v.as_bool().ok_or("expected true or false")?;
        Ok(())
    });
    field("autosave_folder", &mut |v| {
        let p = PathBuf::from(v.as_str().ok_or("expected a folder path in quotes")?);
        if !p.is_absolute() {
            return Err(format!("\"{}\" is not a full path", p.display()));
        }
        s.autosave_folder = Some(p);
        Ok(())
    });
    field("pinned_apps", &mut |v| {
        s.pinned_apps = pinned_apps(v)?;
        Ok(())
    });
}

fn optional_hotkey(v: &Value) -> Result<Option<Hotkey>, String> {
    let text = v.as_str().ok_or("expected shortcut text or \"\"")?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    Hotkey::parse(text).map(Some)
}

fn pinned_apps(v: &Value) -> Result<Vec<String>, String> {
    let list = v
        .as_array()
        .ok_or("expected a list of executable names like [\"brave.exe\"]")?;
    let mut out = Vec::new();
    for item in list {
        let raw = item
            .as_str()
            .ok_or("pinned app entries must be text like \"brave.exe\"")?;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("pinned app entry cannot be empty".into());
        }
        let name = Path::new(trimmed)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(trimmed)
            .to_ascii_lowercase();
        if !out.contains(&name) {
            out.push(name);
        }
    }
    Ok(out)
}

fn palette(v: &Value) -> Result<Vec<[u8; 4]>, String> {
    let list = v
        .as_array()
        .ok_or("expected a list like [\"#FF3B30\", ...]")?;
    if list.is_empty() || list.len() > 16 {
        return Err(format!("needs 1–16 colours, got {}", list.len()));
    }
    list.iter()
        .map(|c| hex(c.as_str().ok_or("colours must be text like \"#FF3B30\"")?))
        .collect()
}

/// `#RRGGBB` or `#RRGGBBAA`.
pub(crate) fn hex(s: &str) -> Result<[u8; 4], String> {
    let bad = || format!("\"{s}\" is not a colour like #FF3B30");
    let h = s.strip_prefix('#').ok_or_else(bad)?;
    if !(h.len() == 6 || h.len() == 8) || !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(bad());
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|_| bad());
    let a = if h.len() == 8 { byte(6)? } else { 255 };
    if a == 0 {
        return Err(format!(
            "\"{s}\" is fully transparent (alpha 00), so it would draw nothing"
        ));
    }
    Ok([byte(0)?, byte(2)?, byte(4)?, a])
}
