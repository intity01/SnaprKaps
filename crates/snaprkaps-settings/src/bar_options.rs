//! The `[bar]` section: how the capture Mode Bar looks and behaves.

use toml::Table;
use toml_edit::{DocumentMut, Item, Table as EditTable};

/// App buttons the bar can show; the rest move into the overflow list. `0` shows no app
/// buttons at all (the default): clicking a window in Window mode already captures it.
pub const BAR_APP_CHOICES: [u8; 3] = [0, 4, 6];

/// Look and behaviour of the capture Mode Bar. The default is the compact solid bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarOptions {
    /// A one-line hint under the bar that follows the capture mode.
    pub hint: bool,
    /// Fade the bar until the pointer is over it.
    pub dim_idle: bool,
    /// One screen button that opens a list, instead of one button per screen.
    pub merge_monitors: bool,
    /// App buttons on the bar: 0 (none), 4 or 6.
    pub max_apps: u8,
    /// Place the bar at the bottom of the screen instead of the top.
    pub bottom: bool,
    /// Short fades for hover and tooltips.
    pub animation: bool,
}

impl Default for BarOptions {
    fn default() -> Self {
        Self {
            hint: false,
            dim_idle: false,
            merge_monitors: false,
            max_apps: 0,
            bottom: false,
            animation: true,
        }
    }
}

impl BarOptions {
    pub fn position(&self) -> &'static str {
        if self.bottom {
            "bottom"
        } else {
            "top"
        }
    }
}

const KNOWN: [&str; 6] = [
    "hint",
    "dim_idle",
    "merge_monitors",
    "max_apps",
    "position",
    "animation",
];

/// Reads a section's on/off keys; a value that is not one keeps its default.
pub(crate) fn parse_switches<const N: usize>(
    table: &Table,
    section: &str,
    switches: [(&str, &mut bool); N],
    problems: &mut Vec<String>,
) {
    for (name, slot) in switches {
        if let Some(v) = table.get(name) {
            match v.as_bool() {
                Some(on) => *slot = on,
                None => problems.push(format!(
                    "{section}.{name}: expected true or false; using the default"
                )),
            }
        }
    }
}

pub(crate) fn parse_bar(table: &Table, out: &mut BarOptions, problems: &mut Vec<String>) {
    for k in table.keys().filter(|k| !KNOWN.contains(&k.as_str())) {
        problems.push(format!("unknown setting \"bar.{k}\" (ignored)"));
    }
    let switches = [
        ("hint", &mut out.hint),
        ("dim_idle", &mut out.dim_idle),
        ("merge_monitors", &mut out.merge_monitors),
        ("animation", &mut out.animation),
    ];
    parse_switches(table, "bar", switches, problems);
    if let Some(v) = table.get("max_apps") {
        match v
            .as_integer()
            .and_then(|n| u8::try_from(n).ok())
            .filter(|n| BAR_APP_CHOICES.contains(n))
        {
            Some(n) => out.max_apps = n,
            None => problems.push("bar.max_apps: expected 0, 4 or 6; using the default".into()),
        }
    }
    if let Some(v) = table.get("position") {
        match v.as_str().map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("top") => out.bottom = false,
            Some("bottom") => out.bottom = true,
            _ => problems
                .push("bar.position: expected \"top\" or \"bottom\"; using the default".into()),
        }
    }
}

pub(crate) fn write_bar_changes(doc: &mut DocumentMut, old: &BarOptions, new: &BarOptions) {
    let mut set = |key: &str, value: Item| {
        if !doc.get("bar").is_some_and(Item::is_table) {
            doc["bar"] = Item::Table(EditTable::new());
        }
        doc["bar"][key] = value;
    };
    for (key, now, before) in [
        ("hint", new.hint, old.hint),
        ("dim_idle", new.dim_idle, old.dim_idle),
        ("merge_monitors", new.merge_monitors, old.merge_monitors),
        ("animation", new.animation, old.animation),
    ] {
        if now != before {
            set(key, toml_edit::value(now));
        }
    }
    if new.max_apps != old.max_apps {
        set("max_apps", toml_edit::value(i64::from(new.max_apps)));
    }
    if new.bottom != old.bottom {
        set("position", toml_edit::value(new.position()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{commented_defaults_toml, parse, update_toml, validate_for_save, Settings};

    #[test]
    fn defaults_are_the_compact_bar_and_hide_is_tab() {
        let s = Settings::default();
        assert_eq!(s.bar, BarOptions::default());
        assert_eq!(s.bar_keys.hide.label(), "Tab");
        assert!(validate_for_save(&s, false).is_empty());
    }

    #[test]
    fn reads_every_option_and_reports_bad_values() {
        let (s, problems) = parse(
            "[bar]\nhint = false\ndim_idle = true\nmerge_monitors = true\nmax_apps = 4\n\
             position = \"bottom\"\nanimation = false\n[bar_keys]\nhide = \"H\"\n",
        );
        assert!(problems.is_empty(), "{problems:?}");
        assert!(!s.bar.hint && s.bar.dim_idle && s.bar.merge_monitors);
        assert!(s.bar.bottom && !s.bar.animation);
        assert_eq!(s.bar.max_apps, 4);
        assert_eq!(s.bar_keys.hide.label(), "H");

        let (s, problems) = parse("[bar]\nmax_apps = 5\nposition = \"left\"\nhint = 1\nx = 1\n");
        assert_eq!(s.bar, BarOptions::default());
        assert_eq!(problems.len(), 4, "{problems:?}");
    }

    #[test]
    fn writes_only_changed_bar_keys_and_keeps_comments() {
        let old = Settings::default();
        let mut new = old.clone();
        new.bar.max_apps = 4;
        new.bar.bottom = true;
        let text = update_toml(Some("# mine\n[bar]\nextra = 1 # keep\n"), &old, &new).unwrap();
        assert!(text.contains("# mine") && text.contains("extra = 1 # keep"));
        assert!(text.contains("max_apps = 4") && text.contains("position = \"bottom\""));
        assert!(!text.contains("hint"));
        assert_eq!(parse(&text).0.bar, new.bar);
    }

    #[test]
    fn hide_key_takes_part_in_duplicate_checks() {
        let mut s = Settings::default();
        s.bar_keys.hide = s.bar_keys.region;
        assert!(validate_for_save(&s, false)
            .iter()
            .any(|(field, _)| field == "bar_keys.hide"));
    }

    #[test]
    fn commented_defaults_list_the_bar_and_still_read_as_defaults() {
        let text = commented_defaults_toml();
        assert!(text.contains("# [bar]") && text.contains("# max_apps = 0"));
        let (s, problems) = parse(&text);
        assert!(problems.is_empty());
        assert_eq!(s, Settings::default());
    }
}
