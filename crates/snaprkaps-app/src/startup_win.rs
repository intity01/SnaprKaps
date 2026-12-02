//! Win32 runtime backends for Start-with-Windows (Inno `HKCU Run` vs Store `StartupTask`),
//! updater discovery (`R3`), settings folder reveal, and Windows 11 borderless capture access.

use std::path::{Path, PathBuf};

use snaprkaps_settings::{
    choose_kind, StartupKind, StartupState, RUN_REG_PATH, RUN_VALUE_NAME, STARTUP_TASK_ID,
};
use windows::core::{w, HSTRING, PCWSTR};
use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows::Graphics::Capture::{GraphicsCaptureAccess, GraphicsCaptureAccessKind};
use windows::Security::Authorization::AppCapabilityAccess::AppCapabilityAccessStatus;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_INSUFFICIENT_BUFFER, WIN32_ERROR};
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_BINARY, REG_OPTION_NON_VOLATILE, REG_SZ,
    REG_VALUE_TYPE,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::host::pick;
use crate::reveal;

const STARTUP_APPROVED_PATH: PCWSTR =
    w!(r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run");

pub fn has_package_identity() -> bool {
    let mut len = 0u32;
    // SAFETY: null buffer queries full name length; ERROR_INSUFFICIENT_BUFFER indicates Store package.
    unsafe { GetCurrentPackageFullName(&mut len, None) == ERROR_INSUFFICIENT_BUFFER }
}

pub fn read_startup_state() -> StartupState {
    match choose_kind(has_package_identity()) {
        StartupKind::RegistryRun => read_registry_startup(),
        StartupKind::PackageTask => read_package_startup(),
    }
}

pub fn set_startup_enabled(enable: bool) -> Result<StartupState, String> {
    match choose_kind(has_package_identity()) {
        StartupKind::RegistryRun => {
            set_registry_startup(enable)?;
            Ok(read_registry_startup())
        }
        StartupKind::PackageTask => set_package_startup(enable),
    }
}

fn read_registry_startup() -> StartupState {
    let run_path = HSTRING::from(RUN_REG_PATH);
    let val_name = HSTRING::from(RUN_VALUE_NAME);
    // SAFETY: plain registry read of HKCU Run; handle closed before return.
    let present = unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &run_path, Some(0), KEY_READ, &mut hkey).0 != 0 {
            return StartupState::Disabled;
        }
        let mut typ = REG_VALUE_TYPE::default();
        let mut size = 0u32;
        let rc = RegQueryValueExW(hkey, &val_name, None, Some(&mut typ), None, Some(&mut size));
        let _ = RegCloseKey(hkey);
        rc != ERROR_FILE_NOT_FOUND && rc.0 == 0 && size > 0
    };
    if !present {
        StartupState::Disabled
    } else if is_startup_approved_disabled(&val_name) {
        StartupState::DisabledByUser
    } else {
        StartupState::Enabled
    }
}

fn is_startup_approved_disabled(val_name: &HSTRING) -> bool {
    // SAFETY: plain registry read of HKCU StartupApproved\Run; handle closed unconditionally.
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            STARTUP_APPROVED_PATH,
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .0 != 0
        {
            return false;
        }
        let mut typ = REG_VALUE_TYPE::default();
        let mut buf = [0u8; 16];
        let mut size = buf.len() as u32;
        let rc = RegQueryValueExW(
            hkey,
            val_name,
            None,
            Some(&mut typ),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        let _ = RegCloseKey(hkey);
        rc.0 == 0 && typ == REG_BINARY && size >= 1 && (buf[0] & 1) != 0
    }
}

fn set_registry_startup(enable: bool) -> Result<(), String> {
    let run_path = HSTRING::from(RUN_REG_PATH);
    let val_name = HSTRING::from(RUN_VALUE_NAME);
    // SAFETY: writing/deleting HKCU Run value for SnaprKaps; HKEY closed on every branch.
    unsafe {
        if enable {
            let exe = std::env::current_exe().map_err(|e| {
                let what = pick("หา SnaprKaps.exe ไม่พบ", "Cannot locate SnaprKaps.exe");
                format!("{what}: {e}")
            })?;
            let quoted = format!("\"{}\"", exe.display());
            let utf16: Vec<u16> = quoted.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = std::slice::from_raw_parts(utf16.as_ptr() as *const u8, utf16.len() * 2);
            let mut hkey = HKEY::default();
            let rc: WIN32_ERROR = RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &run_path,
                Some(0),
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut hkey,
                None,
            );
            if rc.0 != 0 {
                return Err(registry_error(
                    pick(
                        "เปิดคีย์ Run ใน registry ไม่ได้",
                        "Cannot open the Run registry key",
                    ),
                    rc.0,
                ));
            }
            let set_rc = RegSetValueExW(hkey, &val_name, Some(0), REG_SZ, Some(bytes));
            let _ = RegCloseKey(hkey);
            if set_rc.0 != 0 {
                return Err(registry_error(
                    pick("เขียนค่า Run ไม่ได้", "Cannot write the Run registry value"),
                    set_rc.0,
                ));
            }
        } else {
            let mut hkey = HKEY::default();
            let rc = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                &run_path,
                Some(0),
                KEY_SET_VALUE,
                &mut hkey,
            );
            if rc.0 == 0 {
                let del_rc = RegDeleteValueW(hkey, &val_name);
                let _ = RegCloseKey(hkey);
                if del_rc.0 != 0 && del_rc != ERROR_FILE_NOT_FOUND {
                    return Err(registry_error(
                        pick("ลบค่า Run ไม่ได้", "Cannot remove the Run registry value"),
                        del_rc.0,
                    ));
                }
            }
        }
    }
    Ok(())
}

fn read_package_startup() -> StartupState {
    let Ok(op) = StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID)) else {
        return StartupState::Unavailable(
            pick("เรียก StartupTask ไม่ได้", "Windows StartupTask failed").into(),
        );
    };
    let Ok(task) = op.join() else {
        return StartupState::Unavailable(
            pick(
                "แพ็กเกจไม่ได้ประกาศ StartupTask",
                "No StartupTask declared in the package",
            )
            .into(),
        );
    };
    map_task_state(task.State().ok())
}

fn set_package_startup(enable: bool) -> Result<StartupState, String> {
    let task = StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK_ID))
        .map_err(|e| e.message())?
        .join()
        .map_err(|e| e.message())?;
    if enable {
        let s = task
            .RequestEnableAsync()
            .map_err(|e| e.message())?
            .join()
            .map_err(|e| e.message())?;
        Ok(map_task_state(Some(s)))
    } else {
        task.Disable().map_err(|e| e.message())?;
        Ok(map_task_state(task.State().ok()))
    }
}

fn map_task_state(s: Option<StartupTaskState>) -> StartupState {
    match s {
        Some(StartupTaskState::Enabled) => StartupState::Enabled,
        Some(StartupTaskState::Disabled) => StartupState::Disabled,
        Some(StartupTaskState::DisabledByUser) => StartupState::DisabledByUser,
        Some(StartupTaskState::DisabledByPolicy) => StartupState::DisabledByPolicy,
        Some(StartupTaskState::EnabledByPolicy) => StartupState::EnabledByPolicy,
        _ => StartupState::Unavailable(
            pick("ไม่รู้จักสถานะของแพ็กเกจ", "Unknown package startup state").into(),
        ),
    }
}

pub fn open_windows_startup_settings() {
    // SAFETY: opens Windows ms-settings URI via shell.
    unsafe {
        let _ = ShellExecuteW(
            None,
            w!("open"),
            w!("ms-settings:startupapps"),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

pub fn open_settings_location(path: &Path) {
    if path.exists() {
        reveal::in_explorer(path);
    } else if let Some(parent) = path.parent() {
        let target = HSTRING::from(parent.as_os_str());
        // SAFETY: opens folder in Explorer.
        unsafe {
            let _ = ShellExecuteW(None, w!("open"), &target, None, None, SW_SHOWNORMAL);
        }
    }
}

pub fn updater_exe() -> Option<PathBuf> {
    if has_package_identity() {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let candidate = exe.parent()?.join("SnaprKaps-update.exe");
    candidate.is_file().then_some(candidate)
}

pub fn launch_updater() -> Result<(), String> {
    let exe = updater_exe().ok_or_else(|| {
        pick(
            "ไม่พบ SnaprKaps-update.exe",
            "SnaprKaps-update.exe is not present",
        )
    })?;
    std::process::Command::new(exe)
        .spawn()
        .map(|_| ())
        .map_err(|e| {
            let what = pick("เปิดตัวอัปเดตไม่ได้", "Failed to start the updater");
            format!("{what}: {e}")
        })
}

pub fn request_borderless_access() -> Result<(), String> {
    let failed = |e: windows::core::Error| {
        let what = pick("ขอสิทธิ์จาก Windows ไม่ได้", "Windows capture access failed");
        format!("{what}: {}", e.message())
    };
    let status = GraphicsCaptureAccess::RequestAccessAsync(GraphicsCaptureAccessKind::Borderless)
        .map_err(failed)?
        .join()
        .map_err(failed)?;
    if status == AppCapabilityAccessStatus::Allowed {
        Ok(())
    } else {
        Err(pick(
            "Windows ไม่ให้สิทธิ์ ยังจับแอปได้ แต่อาจมีกรอบสีเหลือง",
            "Windows did not allow it. App capture still works; a yellow border may show.",
        )
        .into())
    }
}

fn registry_error(what: &str, code: u32) -> String {
    format!("{what} ({code})")
}
