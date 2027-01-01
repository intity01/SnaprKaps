//! Parsing `[bar_keys]`, `[editor_keys]` and `[frame]` sections from `settings.toml`.

use std::path::PathBuf;

use toml::{Table, Value};

use crate::hotkey::{Hotkey, KeyScope};
use crate::parse::hex;
use crate::schema::{
    BarShortcuts, EditorShortcuts, FrameAspect, FrameBg, FrameSettings, GRADIENT_PRESETS,
    MAX_WALLPAPER_BLUR,
};

pub fn parse_bar_keys(table: &Table, out: &mut BarShortcuts, problems: &mut Vec<String>) {
    let known = [
        "region",
        "window",
        "fullscreen",
        "app_1",
        "app_2",
        "app_3",
        "app_4",
        "app_5",
        "app_6",
        "screen_1",
        "screen_2",
        "screen_3",
        "screen_4",
        "all_screens",
        "shape",
        "ratio",
        "cancel",
        "hide",
    ];
    for k in table.keys().filter(|k| !known.contains(&k.as_str())) {
        problems.push(format!("unknown setting \"bar_keys.{k}\" (ignored)"));
    }
    let [s1, s2, s3, s4] = &mut out.screens;
    let optional = [
        ("screen_1", s1),
        ("screen_2", s2),
        ("screen_3", s3),
        ("screen_4", s4),
        ("all_screens", &mut out.all_screens),
        ("shape", &mut out.shape),
        ("ratio", &mut out.ratio),
    ];
    for (name, slot) in optional {
        let Some(v) = table.get(name) else { continue };
        match v.as_str().map(str::trim) {
            Some("") => *slot = None,
            Some(text) => match Hotkey::parse_in(text, KeyScope::CaptureBar) {
                Ok(hk) => *slot = Some(hk),
                Err(e) => problems.push(format!("bar_keys.{name}: {e}; using the default")),
            },
            None => problems.push(format!(
                "bar_keys.{name}: expected shortcut text; using the default"
            )),
        }
    }
    let [a0, a1, a2, a3, a4, a5] = &mut out.apps;
    let pairs: [(&str, &mut Hotkey); 11] = [
        ("region", &mut out.region),
        ("window", &mut out.window),
        ("fullscreen", &mut out.fullscreen),
        ("app_1", a0),
        ("app_2", a1),
        ("app_3", a2),
        ("app_4", a3),
        ("app_5", a4),
        ("app_6", a5),
        ("cancel", &mut out.cancel),
        ("hide", &mut out.hide),
    ];
    for (name, slot) in pairs {
        if let Some(v) = table.get(name) {
            match v
                .as_str()
                .ok_or_else(|| "expected shortcut text".to_string())
                .and_then(|s| Hotkey::parse_in(s, KeyScope::CaptureBar))
            {
                Ok(hk) => *slot = hk,
                Err(e) => problems.push(format!("bar_keys.{name}: {e}; using the default")),
            }
        }
    }
    // These two came later: their defaults give way to a key the user already uses.
    let (shape, ratio) = (out.shape, out.ratio);
    if !table.contains_key("shape") {
        out.shape = None;
    }
    if !table.contains_key("ratio") {
        out.ratio = None;
    }
    let free = |key: Option<Hotkey>, out: &BarShortcuts| {
        key.filter(|k| out.assigned().iter().all(|(_, used)| used != k))
    };
    if out.shape.is_none() && !table.contains_key("shape") {
        out.shape = free(shape, out);
    }
    if out.ratio.is_none() && !table.contains_key("ratio") {
        out.ratio = free(ratio, out);
    }
}

pub fn parse_editor_keys(table: &Table, out: &mut EditorShortcuts, problems: &mut Vec<String>) {
    let known = [
        "select",
        "arrow",
        "rect",
        "pen",
        "highlighter",
        "text",
        "step",
        "blur",
        "pixelate",
        "crop",
        "undo",
        "redo",
        "copy",
        "save",
        "zoom_fit",
        "zoom_actual",
        "delete",
        "deselect",
    ];
    for k in table.keys().filter(|k| !known.contains(&k.as_str())) {
        problems.push(format!("unknown setting \"editor_keys.{k}\" (ignored)"));
    }
    let pairs: [(&str, &mut Hotkey); 18] = [
        ("select", &mut out.select),
        ("arrow", &mut out.arrow),
        ("rect", &mut out.rect),
        ("pen", &mut out.pen),
        ("highlighter", &mut out.highlighter),
        ("text", &mut out.text),
        ("step", &mut out.step),
        ("blur", &mut out.blur),
        ("pixelate", &mut out.pixelate),
        ("crop", &mut out.crop),
        ("undo", &mut out.undo),
        ("redo", &mut out.redo),
        ("copy", &mut out.copy),
        ("save", &mut out.save),
        ("zoom_fit", &mut out.zoom_fit),
        ("zoom_actual", &mut out.zoom_actual),
        ("delete", &mut out.delete),
        ("deselect", &mut out.deselect),
    ];
    for (name, slot) in pairs {
        if let Some(v) = table.get(name) {
            match v
                .as_str()
                .ok_or_else(|| "expected shortcut text".to_string())
                .and_then(|s| Hotkey::parse_in(s, KeyScope::Editor))
            {
                Ok(hk) => *slot = hk,
                Err(e) => problems.push(format!("editor_keys.{name}: {e}; using the default")),
            }
        }
    }
}

pub fn parse_frame(table: &Table, out: &mut FrameSettings, problems: &mut Vec<String>) {
    let known = [
        "enabled",
        "background",
        "wallpaper_blur",
        "padding",
        "corner_radius",
        "shadow",
        "aspect",
        "window_bar",
    ];
    for k in table.keys().filter(|k| !known.contains(&k.as_str())) {
        problems.push(format!("unknown setting \"frame.{k}\" (ignored)"));
    }
    let mut check = |name: &str, f: &mut dyn FnMut(&Value) -> Result<(), String>| {
        if let Some(v) = table.get(name) {
            if let Err(e) = f(v) {
                problems.push(format!("frame.{name}: {e}; using the default"));
            }
        }
    };
    check("enabled", &mut |v| {
        out.enabled = v.as_bool().ok_or("expected true or false")?;
        Ok(())
    });
    check("background", &mut |v| {
        let s = v.as_str().ok_or("expected frame background text")?;
        out.background = parse_frame_bg(s)?;
        Ok(())
    });
    check("wallpaper_blur", &mut |v| {
        let n = v
            .as_integer()
            .ok_or_else(|| format!("expected an integer 0–{MAX_WALLPAPER_BLUR}"))?;
        if !(0..=i64::from(MAX_WALLPAPER_BLUR)).contains(&n) {
            return Err(format!("{n} is outside 0–{MAX_WALLPAPER_BLUR}"));
        }
        out.wallpaper_blur = n as u32;
        Ok(())
    });
    check("padding", &mut |v| {
        let n = v.as_integer().ok_or("expected an integer 0–256")?;
        if !(0..=256).contains(&n) {
            return Err(format!("{n} is outside 0–256"));
        }
        out.padding = n as u32;
        Ok(())
    });
    check("corner_radius", &mut |v| {
        let n = v.as_integer().ok_or("expected an integer 0–64")?;
        if !(0..=64).contains(&n) {
            return Err(format!("{n} is outside 0–64"));
        }
        out.corner_radius = n as u32;
        Ok(())
    });
    check("shadow", &mut |v| {
        let s = v
            .as_float()
            .or_else(|| v.as_integer().map(|i| i as f64))
            .ok_or("expected a number 0.0–1.0")?;
        if !s.is_finite() || !(0.0..=1.0).contains(&s) {
            return Err(format!("{s} is outside 0.0–1.0"));
        }
        out.shadow = s as f32;
        Ok(())
    });
    check("aspect", &mut |v| {
        let s = v.as_str().ok_or("expected auto, 16:9, 1:1, or 4:3")?;
        out.aspect = FrameAspect::parse(s)?;
        Ok(())
    });
    check("window_bar", &mut |v| {
        out.window_bar = v.as_bool().ok_or("expected true or false")?;
        Ok(())
    });
}

pub fn format_frame_bg(bg: &FrameBg) -> String {
    match bg {
        FrameBg::Wallpaper => "wallpaper".into(),
        FrameBg::Solid([r, g, b, a]) => {
            if *a == 255 {
                format!("solid:#{r:02X}{g:02X}{b:02X}")
            } else {
                format!("solid:#{r:02X}{g:02X}{b:02X}{a:02X}")
            }
        }
        FrameBg::Gradient(id) => format!("gradient:{id}"),
        FrameBg::Image(p) => format!("image:{}", p.display()),
        FrameBg::Blur => "blur".into(),
    }
}

pub fn parse_frame_bg(raw: &str) -> Result<FrameBg, String> {
    let t = raw.trim();
    if t.eq_ignore_ascii_case("wallpaper") {
        return Ok(FrameBg::Wallpaper);
    }
    if t.eq_ignore_ascii_case("blur") {
        return Ok(FrameBg::Blur);
    }
    if let Some(c) = t.strip_prefix("solid:") {
        return Ok(FrameBg::Solid(hex(c.trim())?));
    }
    if t.starts_with('#') {
        return Ok(FrameBg::Solid(hex(t)?));
    }
    if let Some(id) = t.strip_prefix("gradient:") {
        let id = id.trim();
        if GRADIENT_PRESETS.iter().any(|(name, _, _)| *name == id) {
            return Ok(FrameBg::Gradient(id.to_string()));
        }
        return Err(format!("unknown gradient preset \"{id}\""));
    }
    if GRADIENT_PRESETS.iter().any(|(name, _, _)| *name == t) {
        return Ok(FrameBg::Gradient(t.to_string()));
    }
    if let Some(path) = t.strip_prefix("image:") {
        let p = PathBuf::from(path.trim());
        if path.trim().is_empty() || !p.is_absolute() {
            return Err("image background needs a full file path".into());
        }
        return Ok(FrameBg::Image(p));
    }
    Err(format!("invalid frame background \"{raw}\""))
}
