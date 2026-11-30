//! Comment-preserving `settings.toml` writer, external-change detection and validation.

use std::path::Path;

use toml_edit::{Array, DocumentMut, Item, Table, Value};

use crate::bar_options::write_bar_changes;
use crate::files::write_atomic;
use crate::hotkey::Hotkey;
use crate::labels::qualified_label;
use crate::parse_sections::format_frame_bg;
use crate::shortcut_rules::{issue_message, validate_all};
use crate::Settings;

/// Content fingerprint for detecting external edits to `settings.toml` while the UI is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileFingerprint {
    pub len: u64,
    pub hash: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteOutcome {
    Written(Option<FileFingerprint>),
    ExternalChange,
    /// The file on disk is not valid UTF-8 TOML; only `force` replaces it.
    Unreadable,
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

pub fn fingerprint_bytes(bytes: &[u8]) -> FileFingerprint {
    FileFingerprint {
        len: bytes.len() as u64,
        hash: fnv1a(bytes),
    }
}

pub fn fingerprint(path: &Path) -> std::io::Result<Option<FileFingerprint>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(fingerprint_bytes(&bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The ranges a value may be saved with; the settings window's sliders cover exactly these.
pub const WIDTH_RANGE: std::ops::RangeInclusive<f32> = 1.0..=64.0;
pub const PADDING_RANGE: std::ops::RangeInclusive<u32> = 0..=256;
pub const CORNER_RANGE: std::ops::RangeInclusive<u32> = 0..=64;
pub const SHADOW_RANGE: std::ops::RangeInclusive<f32> = 0.0..=1.0;

/// Validates all fields before writing; returns `(field_key, message)` pairs.
pub fn validate_for_save(s: &Settings, thai: bool) -> Vec<(String, String)> {
    let mut errs: Vec<(String, String)> = Vec::new();
    let mut wrong = |field: &str, th: &str, en: &str| {
        errs.push((field.into(), if thai { th } else { en }.into()));
    };
    if s.palette.is_empty() || s.palette.len() > 16 {
        wrong("palette", "ต้องมี 1–16 สี", "needs 1–16 colours");
    }
    if s.palette.iter().any(|c| c[3] == 0) {
        wrong(
            "palette",
            "ใช้สีโปร่งใสทั้งหมดไม่ได้",
            "a fully transparent colour is not allowed",
        );
    }
    if !s.width.is_finite() || !WIDTH_RANGE.contains(&s.width) {
        wrong("width", "ต้องอยู่ระหว่าง 1–64", "must be 1–64");
    }
    if s.autosave_folder.as_ref().is_some_and(|p| !p.is_absolute()) {
        wrong("autosave_folder", "ต้องเป็นที่อยู่เต็ม", "must be a full path");
    }
    if !PADDING_RANGE.contains(&s.frame.padding) {
        wrong("frame.padding", "ต้องอยู่ระหว่าง 0–256", "must be 0–256");
    }
    if !CORNER_RANGE.contains(&s.frame.corner_radius) {
        wrong("frame.corner_radius", "ต้องอยู่ระหว่าง 0–64", "must be 0–64");
    }
    if !s.frame.shadow.is_finite() || !SHADOW_RANGE.contains(&s.frame.shadow) {
        wrong("frame.shadow", "ต้องอยู่ระหว่าง 0.0–1.0", "must be 0.0–1.0");
    }
    for issue in validate_all(s) {
        errs.push((issue.field.to_string(), issue_message(&issue, thai)));
    }
    errs
}

/// One validation error as a line to show: the setting's name, then what is wrong.
pub fn describe_error((field, message): &(String, String), thai: bool) -> String {
    format!("{}: {message}", qualified_label(field, thai))
}

/// Updates only keys where `new` differs from `old`, preserving comments, key order and unknown
/// user keys.
pub fn update_toml(
    existing: Option<&str>,
    old: &Settings,
    new: &Settings,
) -> Result<String, String> {
    let mut doc: DocumentMut = match existing {
        Some(text) => text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .parse()
            .map_err(|e| format!("cannot update invalid TOML: {e}"))?,
        None => DocumentMut::new(),
    };
    write_top_changes(&mut doc, old, new);
    write_section_changes(&mut doc, old, new);
    write_bar_changes(&mut doc, &old.bar, &new.bar);
    let rendered = doc.to_string();
    if rendered.trim().is_empty() {
        return Ok("# snapr settings\n".into());
    }
    Ok(rendered)
}

fn write_top_changes(doc: &mut DocumentMut, old: &Settings, new: &Settings) {
    if new.hotkey != old.hotkey {
        doc["hotkey"] = toml_edit::value(new.hotkey.label());
    }
    set_opt_hotkey(
        doc,
        "hotkey_fullscreen",
        old.hotkey_fullscreen,
        new.hotkey_fullscreen,
    );
    set_opt_hotkey(doc, "hotkey_repeat", old.hotkey_repeat, new.hotkey_repeat);
    set_opt_hotkey(
        doc,
        "hotkey_last_editor",
        old.hotkey_last_editor,
        new.hotkey_last_editor,
    );
    if new.palette != old.palette {
        let mut arr = Array::new();
        for [r, g, b, a] in &new.palette {
            let s = if *a == 255 {
                format!("#{r:02X}{g:02X}{b:02X}")
            } else {
                format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
            };
            arr.push(s);
        }
        doc["palette"] = Item::Value(Value::Array(arr));
    }
    if (new.width - old.width).abs() > 1e-4 {
        doc["width"] = toml_edit::value(new.width as f64);
    }
    if new.autosave != old.autosave {
        doc["autosave"] = toml_edit::value(new.autosave);
    }
    if new.autosave_folder != old.autosave_folder {
        match &new.autosave_folder {
            Some(p) => doc["autosave_folder"] = toml_edit::value(p.display().to_string()),
            None => {
                doc.remove("autosave_folder");
            }
        }
    }
    if new.pinned_apps != old.pinned_apps {
        let mut arr = Array::new();
        for app in &new.pinned_apps {
            arr.push(app.as_str());
        }
        doc["pinned_apps"] = Item::Value(Value::Array(arr));
    }
}

fn write_section_changes(doc: &mut DocumentMut, old: &Settings, new: &Settings) {
    for ((k, nv), (_, ov)) in new
        .bar_keys
        .entries()
        .iter()
        .zip(old.bar_keys.entries().iter())
    {
        if nv != ov {
            let key = k.strip_prefix("bar_keys.").unwrap_or(k);
            ensure_table(doc, "bar_keys")[key] = toml_edit::value(nv.label());
        }
    }
    for ((k, nv), (_, ov)) in new
        .bar_keys
        .optional_entries()
        .into_iter()
        .zip(old.bar_keys.optional_entries())
    {
        if nv != ov {
            let key = k.strip_prefix("bar_keys.").unwrap_or(k);
            let text = nv.map_or_else(String::new, |k| k.label());
            ensure_table(doc, "bar_keys")[key] = toml_edit::value(text);
        }
    }
    for ((k, nv), (_, ov)) in new
        .editor_keys
        .entries()
        .iter()
        .zip(old.editor_keys.entries().iter())
    {
        if nv != ov {
            let key = k.strip_prefix("editor_keys.").unwrap_or(k);
            ensure_table(doc, "editor_keys")[key] = toml_edit::value(nv.label());
        }
    }
    let (nf, of) = (&new.frame, &old.frame);
    if nf.enabled != of.enabled {
        ensure_table(doc, "frame")["enabled"] = toml_edit::value(nf.enabled);
    }
    if nf.background != of.background {
        ensure_table(doc, "frame")["background"] =
            toml_edit::value(format_frame_bg(&nf.background));
    }
    if nf.padding != of.padding {
        ensure_table(doc, "frame")["padding"] = toml_edit::value(nf.padding as i64);
    }
    if nf.corner_radius != of.corner_radius {
        ensure_table(doc, "frame")["corner_radius"] = toml_edit::value(nf.corner_radius as i64);
    }
    if (nf.shadow - of.shadow).abs() > 1e-4 {
        ensure_table(doc, "frame")["shadow"] =
            toml_edit::value((nf.shadow as f64 * 100.0).round() / 100.0);
    }
    if nf.aspect != of.aspect {
        ensure_table(doc, "frame")["aspect"] = toml_edit::value(nf.aspect.as_str());
    }
    if nf.window_bar != of.window_bar {
        ensure_table(doc, "frame")["window_bar"] = toml_edit::value(nf.window_bar);
    }
}

fn ensure_table<'a>(doc: &'a mut DocumentMut, name: &str) -> &'a mut Table {
    if !doc.get(name).is_some_and(Item::is_table) {
        doc[name] = Item::Table(Table::new());
    }
    doc[name].as_table_mut().expect("just inserted table above")
}

fn set_opt_hotkey(doc: &mut DocumentMut, key: &str, old: Option<Hotkey>, new: Option<Hotkey>) {
    if new != old {
        let text = new.map_or_else(String::new, |k| k.label());
        doc[key] = toml_edit::value(text);
    }
}

/// Validates and atomically writes `settings.toml`, checking `expected` against on-disk bytes
/// unless `force` is true. Only the values that differ from what the file says now are written.
/// A file that cannot be parsed is replaced whole, and only with `force`.
pub fn save_file(
    path: &Path,
    expected: Option<FileFingerprint>,
    force: bool,
    new: &Settings,
    thai: bool,
) -> Result<WriteOutcome, String> {
    let errs = validate_for_save(new, thai);
    if !errs.is_empty() {
        let lines: Vec<String> = errs.iter().map(|e| describe_error(e, thai)).collect();
        return Err(lines.join("; "));
    }
    let failed = |thai_text: &str, english: &str, e: std::io::Error| {
        let what = if thai { thai_text } else { english };
        format!("{what} {}: {e}", path.display())
    };
    let current = match std::fs::read(path) {
        Ok(b) => Some(b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(failed("อ่านไฟล์ไม่ได้", "Could not read", e)),
    };
    let actual_fp = current.as_deref().map(fingerprint_bytes);
    if !force && actual_fp != expected {
        return Ok(WriteOutcome::ExternalChange);
    }
    let existing = match current.as_deref().map(readable) {
        Some(None) if !force => return Ok(WriteOutcome::Unreadable),
        text => text.flatten(),
    };
    let (on_disk, _) = crate::parse(existing.unwrap_or_default());
    let updated = update_toml(existing, &on_disk, new)?;
    write_atomic(path, updated.as_bytes(), true)
        .map_err(|e| failed("เขียนไฟล์ไม่ได้", "Could not write", e))?;
    let next_fp = Some(fingerprint_bytes(updated.as_bytes()));
    Ok(WriteOutcome::Written(next_fp))
}

/// The file's text, when it is UTF-8 and parses as TOML.
pub fn readable(bytes: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(bytes).ok()?;
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    body.parse::<DocumentMut>().is_ok().then_some(text)
}
