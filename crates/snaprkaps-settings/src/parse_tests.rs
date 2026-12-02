//! Unit tests for `settings.toml` parsing.

use std::path::{Path, PathBuf};

use crate::schema::{FrameAspect, FrameBg};
use crate::{load, parse, Settings};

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
fn reads_snapr_003_fields_and_sections() {
    let (s, p) = parse(
        r##"
hotkey_fullscreen = "PrintScreen"
hotkey_repeat = ""
pinned_apps = ["Brave.EXE", "brave.exe", "Discord.exe"]
[bar_keys]
region = "Q"
[editor_keys]
pen = "W"
[frame]
enabled = true
background = "blur"
padding = 48
corner_radius = 16
shadow = 0.75
aspect = "16:9"
window_bar = true
"##,
    );
    assert!(p.is_empty(), "{p:?}");
    assert_eq!(s.hotkey_fullscreen.unwrap().label(), "PrintScreen");
    assert_eq!(s.hotkey_repeat, None);
    assert_eq!(s.pinned_apps, vec!["brave.exe", "discord.exe"]);
    assert_eq!(s.bar_keys.region.label(), "Q");
    assert_eq!(s.editor_keys.pen.label(), "W");
    assert!(s.frame.enabled);
    assert_eq!(s.frame.background, FrameBg::Blur);
    assert_eq!(s.frame.padding, 48);
    assert_eq!(s.frame.corner_radius, 16);
    assert!((s.frame.shadow - 0.75).abs() < 1e-4);
    assert_eq!(s.frame.aspect, FrameAspect::Ratio16x9);
    assert!(s.frame.window_bar);
}

#[test]
fn a_fully_transparent_colour_is_refused() {
    let (s, p) = parse("palette = [\"#FF000000\", \"#00FF00\"]\n");
    assert_eq!(s.palette, Settings::default().palette);
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(p[0].contains("transparent"), "{p:?}");
    let (s, p) = parse("palette = [\"#FF000001\"]\n");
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
