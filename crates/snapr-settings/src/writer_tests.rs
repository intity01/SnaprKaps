//! Unit tests for comment-preserving `settings.toml` writes and validation.

use std::path::PathBuf;

use crate::hotkey::Hotkey;
use crate::parse;
use crate::schema::{FrameAspect, FrameBg};
use crate::{
    commented_defaults_toml, fingerprint, save_file, update_toml, validate_for_save,
    write_commented_defaults_if_missing, Settings, WriteOutcome,
};

#[test]
fn update_toml_preserves_comments_order_and_unknown_keys() {
    let orig = concat!(
        "# user header comment\n",
        "custom_note = \"keep me\"\n",
        "hotkey = \"Ctrl+Alt+S\" # inline note\n",
        "width = 4\n",
        "\n",
        "[frame]\n",
        "# frame comment\n",
        "padding = 64\n",
    );
    let old = Settings::default();
    let mut new = Settings {
        width: 8.0,
        pinned_apps: vec!["brave.exe".into()],
        ..Default::default()
    };
    new.frame.enabled = true;

    let out = update_toml(Some(orig), &old, &new).unwrap();
    assert!(out.contains("# user header comment"), "{out}");
    assert!(out.contains("custom_note = \"keep me\""), "{out}");
    assert!(
        out.contains("hotkey = \"Ctrl+Alt+S\" # inline note"),
        "{out}"
    );
    assert!(out.contains("# frame comment"), "{out}");
    assert!(out.contains("width = 8"), "{out}");
    assert!(out.contains("enabled = true"), "{out}");
    assert!(out.contains("padding = 64"), "{out}");
    assert!(out.contains("pinned_apps = [\"brave.exe\"]"), "{out}");

    let (parsed, problems) = parse(&out);
    assert_eq!(problems.len(), 1, "only custom_note unknown: {problems:?}");
    assert_eq!(parsed.width, 8.0);
    assert!(parsed.frame.enabled);
    assert_eq!(parsed.pinned_apps, vec!["brave.exe"]);
}

#[test]
fn commented_defaults_parses_to_all_defaults_with_no_problems() {
    let text = commented_defaults_toml();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        assert!(line.trim_start().starts_with('#'), "not comment: {line}");
    }
    assert_eq!(parse(&text), (Settings::default(), vec![]));
}

#[test]
fn external_change_blocks_overwrite_until_forced() {
    let dir = std::env::temp_dir().join(format!("snapr-writer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    std::fs::write(&path, "width = 4\n").unwrap();
    let fp = fingerprint(&path).unwrap();

    // External edit on disk after opening Settings window.
    std::fs::write(&path, "# edited manually\nwidth = 12\n").unwrap();

    let old = Settings::default();
    let new = Settings {
        autosave: true,
        ..Default::default()
    };

    let res = save_file(&path, fp, false, &old, &new, false).unwrap();
    assert_eq!(res, WriteOutcome::ExternalChange);
    assert!(!std::fs::read_to_string(&path).unwrap().contains("autosave"));

    let res = save_file(&path, fp, true, &old, &new, false).unwrap();
    assert!(matches!(res, WriteOutcome::Written(Some(_))));
    let after = std::fs::read_to_string(&path).unwrap();
    assert!(after.contains("# edited manually"));
    assert!(after.contains("autosave = true"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn invalid_settings_are_refused_before_writing() {
    let bad = Settings {
        width: 999.0,
        autosave_folder: Some(PathBuf::from("relative")),
        hotkey: Hotkey::plain(b'A' as u32),
        ..Default::default()
    };
    let errs = validate_for_save(&bad, false);
    assert!(errs.iter().any(|(k, _)| k == "width"), "{errs:?}");
    assert!(errs.iter().any(|(k, _)| k == "autosave_folder"), "{errs:?}");
    assert!(errs.iter().any(|(k, _)| k == "hotkey"), "{errs:?}");

    let dir = std::env::temp_dir().join(format!("snapr-writer-bad-{}", std::process::id()));
    let path = dir.join("settings.toml");
    assert!(save_file(&path, None, false, &Settings::default(), &bad, false).is_err());
    assert!(!path.exists());
}

#[test]
fn write_commented_defaults_does_not_clobber_existing_file() {
    let dir = std::env::temp_dir().join(format!("snapr-writer-def-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    write_commented_defaults_if_missing(&path).unwrap();
    assert!(path.is_file());

    std::fs::write(&path, "width = 9\n").unwrap();
    write_commented_defaults_if_missing(&path).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "width = 9\n");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn frame_aspect_and_bg_round_trip_through_writer() {
    let old = Settings::default();
    let mut new = Settings::default();
    new.frame.aspect = FrameAspect::Ratio1x1;
    new.frame.background = FrameBg::Solid([0x12, 0x34, 0x56, 255]);
    let toml = update_toml(None, &old, &new).unwrap();
    let (parsed, problems) = parse(&toml);
    assert!(problems.is_empty(), "{problems:?}");
    assert_eq!(parsed.frame.aspect, FrameAspect::Ratio1x1);
    assert_eq!(
        parsed.frame.background,
        FrameBg::Solid([0x12, 0x34, 0x56, 255])
    );
}

#[test]
fn closing_setup_on_a_new_computer_creates_the_folder_and_file() {
    let root = std::env::temp_dir().join(format!("snapr-writer-new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let path = root.join("snapr").join("settings.toml");
    write_commented_defaults_if_missing(&path).unwrap();
    assert!(path.is_file());
    let _ = std::fs::remove_dir_all(&root);
}
