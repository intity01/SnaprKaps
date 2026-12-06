//! Writing the changed values of the `[bar_keys]`, `[editor_keys]` and `[frame]` tables.

use toml_edit::{DocumentMut, Item, Table};

use crate::parse_sections::format_frame_bg;
use crate::Settings;

pub(super) fn write_section_changes(doc: &mut DocumentMut, old: &Settings, new: &Settings) {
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
    if nf.wallpaper_blur != of.wallpaper_blur {
        ensure_table(doc, "frame")["wallpaper_blur"] = toml_edit::value(nf.wallpaper_blur as i64);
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
