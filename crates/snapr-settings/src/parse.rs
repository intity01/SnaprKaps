//! Reading `settings.toml`. Each field is checked on its own: a bad one keeps its default and
//! adds a problem; the others still apply.

use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::{Hotkey, Settings};

const KNOWN: [&str; 5] = ["hotkey", "palette", "width", "autosave", "autosave_folder"];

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
    field("palette", &mut |v| {
        s.palette = palette(v)?;
        Ok(())
    });
    field("width", &mut |v| {
        let w = v
            .as_float()
            .or_else(|| v.as_integer().map(|i| i as f64))
            .ok_or("expected a number")?;
        if !(1.0..=64.0).contains(&w) {
            return Err(format!("{w} is outside 1–64"));
        }
        s.width = w as f32;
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
    (s, problems)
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
fn hex(s: &str) -> Result<[u8; 4], String> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_missing_give_defaults() {
        assert_eq!(parse(""), (Settings::default(), vec![]));
        let missing = Path::new(r"C:\definitely\not\here\settings.toml");
        assert_eq!(load(missing), (Settings::default(), vec![]));
    }

    #[test]
    fn reads_every_field() {
        let (s, p) = parse(
            r##"
hotkey = "Win+Shift+S"
palette = ["#112233", "#44556680"]
width = 6
autosave = true
autosave_folder = 'D:\Shots'
"##,
        );
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(s.hotkey.label(), "Shift+Win+S");
        assert_eq!(
            s.palette,
            vec![[0x11, 0x22, 0x33, 255], [0x44, 0x55, 0x66, 0x80]]
        );
        assert_eq!(s.width, 6.0);
        assert!(s.autosave);
        assert_eq!(s.autosave_folder, Some(PathBuf::from(r"D:\Shots")));
    }

    #[test]
    fn a_fully_transparent_colour_is_refused() {
        let (s, p) = parse(
            "palette = [\"#FF000000\", \"#00FF00\"]
",
        );
        assert_eq!(s.palette, Settings::default().palette);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("transparent"), "{p:?}");
        let (s, p) = parse(
            "palette = [\"#FF000001\"]
",
        );
        assert!(p.is_empty());
        assert_eq!(s.palette, vec![[255, 0, 0, 1]]);
    }

    #[test]
    fn a_bad_field_keeps_only_its_default() {
        let (s, p) = parse(
            r##"
hotkey = "Shift+S"
palette = ["#12345"]
width = 500
autosave = "yes"
autosave_folder = "relative\\dir"
colour = 1
"##,
        );
        assert_eq!(s, Settings::default());
        assert_eq!(p.len(), 6, "{p:#?}");
        assert!(p.iter().any(|m| m.starts_with("hotkey:")));
        assert!(p.iter().any(|m| m.contains("unknown setting \"colour\"")));

        let (s, p) = parse("hotkey = \"Ctrl+Q\"\nwidth = \"wide\"\n");
        assert_eq!(s.hotkey.label(), "Ctrl+Q");
        assert_eq!(s.width, crate::DEFAULT_WIDTH);
        assert_eq!(p.len(), 1);
    }

    #[test]
    fn accepts_a_byte_order_mark() {
        let (s, p) = parse("\u{feff}hotkey = \"Ctrl+Q\"\n");
        assert!(p.is_empty(), "{p:?}");
        assert_eq!(s.hotkey.label(), "Ctrl+Q");
    }

    #[test]
    fn broken_toml_gives_defaults_and_one_problem() {
        let (s, p) = parse("hotkey = \"Ctrl+Q\nwidth = ");
        assert_eq!(s, Settings::default());
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("not valid TOML"));
    }
}
