//! Clean-up after the rename from `snapr` to SnaprKaps, run once at every start: drops the old
//! start-with-Windows value and brings the old settings over on first run.

use std::path::PathBuf;

use snaprkaps_settings::legacy::{
    is_legacy_run_command, run_command_is_dev_build, should_copy_legacy_settings, LEGACY_DATA_DIR,
    LEGACY_RUN_VALUE,
};
use snaprkaps_settings::{RUN_REG_PATH, RUN_VALUE_NAME};
use windows::core::HSTRING;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, REG_VALUE_TYPE,
};

use crate::applog;

/// Runs both steps and logs what happened. Never fails the start.
pub fn run(settings_path: Option<&PathBuf>) {
    match remove_legacy_run_value() {
        Ok(true) => applog::info("removed the old 'snapr' start-with-Windows entry"),
        Ok(false) => {}
        Err(e) => applog::warn(&format!("could not remove the old 'snapr' entry: {e}")),
    }
    if read_run_value(RUN_VALUE_NAME).is_some_and(|c| run_command_is_dev_build(&c)) {
        match crate::startup_win::repoint_registry_startup() {
            Ok(true) => applog::info("start-with-Windows now opens this copy, not the dev build"),
            Ok(false) => {}
            Err(e) => applog::warn(&format!(
                "could not move start-with-Windows to this copy: {e}"
            )),
        }
    }
    if let Some(new) = settings_path {
        copy_legacy_settings(new);
    }
}

/// Deletes HKCU Run `snapr` when it starts `snapr.exe`. `Ok(true)` when something was removed.
fn remove_legacy_run_value() -> Result<bool, String> {
    let Some(command) = read_run_value(LEGACY_RUN_VALUE) else {
        return Ok(false);
    };
    if !is_legacy_run_command(&command) {
        applog::info("kept a 'snapr' Run entry that does not start snapr.exe");
        return Ok(false);
    }
    let path = HSTRING::from(RUN_REG_PATH);
    let name = HSTRING::from(LEGACY_RUN_VALUE);
    // SAFETY: opens HKCU Run for writing, deletes one value, closes the key on every path.
    unsafe {
        let mut hkey = HKEY::default();
        let rc = RegOpenKeyExW(HKEY_CURRENT_USER, &path, Some(0), KEY_SET_VALUE, &mut hkey);
        if rc.0 != 0 {
            return Err(format!("open Run key: error {}", rc.0));
        }
        let del = RegDeleteValueW(hkey, &name);
        let _ = RegCloseKey(hkey);
        if del.0 != 0 {
            return Err(format!("delete value: error {}", del.0));
        }
    }
    Ok(true)
}

/// The text of a REG_SZ value under HKCU Run, if there is one.
fn read_run_value(value: &str) -> Option<String> {
    let path = HSTRING::from(RUN_REG_PATH);
    let name = HSTRING::from(value);
    let mut buf = [0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let mut typ = REG_VALUE_TYPE::default();
    // SAFETY: reads one value into a live buffer whose byte size is passed in `size`; the key is
    // closed before returning.
    let rc = unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            &path,
            Some(0),
            KEY_QUERY_VALUE,
            &mut hkey,
        )
        .0 != 0
        {
            return None;
        }
        let rc = RegQueryValueExW(
            hkey,
            &name,
            None,
            Some(&mut typ),
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        rc
    };
    if rc.0 != 0 || typ != REG_SZ {
        return None;
    }
    let chars = (size as usize / 2).min(buf.len());
    let text = String::from_utf16_lossy(&buf[..chars]);
    Some(text.trim_end_matches('\0').to_string())
}

/// `%APPDATA%\snapr\settings.toml` -> the new settings file, only when the new one is missing.
fn copy_legacy_settings(new: &PathBuf) {
    let Some(old) = std::env::var_os("APPDATA")
        .map(|d| PathBuf::from(d).join(LEGACY_DATA_DIR).join("settings.toml"))
    else {
        return;
    };
    if !should_copy_legacy_settings(new.exists(), old.is_file()) {
        return;
    }
    let made = new.parent().map_or(Ok(()), std::fs::create_dir_all);
    match made.and_then(|()| std::fs::copy(&old, new)) {
        Ok(_) => applog::info("copied settings from the old 'snapr' folder"),
        Err(e) => applog::warn(&format!("could not copy the old settings: {e}")),
    }
}
