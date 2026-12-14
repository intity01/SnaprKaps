//! What is left over from the app's old name, `snapr`, and what may be cleaned up.
//!
//! Only things that are clearly the old build are touched: a Run value named `snapr` whose
//! command starts `snapr.exe`, and a process whose image file is `snapr.exe`.

use std::path::Path;

/// The old start-with-Windows value name.
pub const LEGACY_RUN_VALUE: &str = "snapr";
/// The old program file name.
pub const LEGACY_EXE: &str = "snapr.exe";
/// The old settings folder under `%APPDATA%`.
pub const LEGACY_DATA_DIR: &str = "snapr";

/// The program a Run command starts: the quoted path, or the text up to the first space.
fn program_of(command: &str) -> &str {
    let c = command.trim();
    if let Some(rest) = c.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        c.split_whitespace().next().unwrap_or("")
    }
}

/// True when `path` names the old program file (any folder, any letter case).
pub fn is_legacy_exe(path: &str) -> bool {
    Path::new(path.trim())
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(LEGACY_EXE))
}

/// True when the `snapr` Run value starts the old program, so removing it is safe.
pub fn is_legacy_run_command(command: &str) -> bool {
    let program = program_of(command);
    // Accept both separators: the value may have been written by hand.
    let file = program.rsplit(['\\', '/']).next().unwrap_or(program);
    file.eq_ignore_ascii_case(LEGACY_EXE)
}

/// True when a `SnaprKaps` Run command starts a build in cargo's `target\` folder. An installed
/// copy then points the entry at itself, so a reboot does not start the dev build.
pub fn run_command_is_dev_build(command: &str) -> bool {
    let program = program_of(command);
    !program.is_empty()
        && crate::channel::Channel::from_exe_path(Path::new(program))
            == crate::channel::Channel::Dev
}

/// Copy the old settings only on first run under the new name; never overwrite.
pub const fn should_copy_legacy_settings(new_exists: bool, old_exists: bool) -> bool {
    !new_exists && old_exists
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_run_entry_pointing_at_dev_build_is_moved() {
        assert!(run_command_is_dev_build(
            r#""C:\src\snapr\target\release\SnaprKaps.exe""#
        ));
        assert!(run_command_is_dev_build(
            r"C:\src\snapr\target\debug\SnaprKaps.exe --x"
        ));
        assert!(!run_command_is_dev_build(
            r#""C:\Users\a\AppData\Local\Programs\SnaprKaps\SnaprKaps.exe""#
        ));
        assert!(!run_command_is_dev_build(""));
    }

    #[test]
    fn legacy_run_entry_matches_the_old_program_only() {
        assert!(is_legacy_run_command(
            r#""C:\Users\u\Documents\GitHub\snapr\target\release\snapr.exe""#
        ));
        assert!(is_legacy_run_command(r"C:\tools\SNAPR.EXE --tray"));
        assert!(is_legacy_run_command(r#""D:\a b\snapr.exe" --x"#));
        assert!(!is_legacy_run_command(
            r#""C:\Users\u\Documents\GitHub\snapr\target\release\SnaprKaps.exe""#
        ));
        assert!(!is_legacy_run_command(r"C:\other\snapr-helper.exe"));
        assert!(!is_legacy_run_command(r"C:\snapr.exe.bak\other.exe"));
        assert!(!is_legacy_run_command(""));
    }

    #[test]
    fn legacy_run_entry_exe_name_check() {
        assert!(is_legacy_exe(r"C:\x\target\release\snapr.exe"));
        assert!(is_legacy_exe("Snapr.exe"));
        assert!(!is_legacy_exe(r"C:\x\SnaprKaps.exe"));
        assert!(!is_legacy_exe(r"C:\snapr.exe\inner.exe"));
    }

    #[test]
    fn legacy_settings_copy_only_when_new_is_missing() {
        assert!(should_copy_legacy_settings(false, true));
        assert!(!should_copy_legacy_settings(true, true));
        assert!(!should_copy_legacy_settings(false, false));
        assert!(!should_copy_legacy_settings(true, false));
    }
}
