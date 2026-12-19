//! Pure start-with-Windows state and backend selection (Inno `HKCU Run` vs Store `StartupTask`).

pub const RUN_REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const RUN_VALUE_NAME: &str = "SnaprKaps";
pub const STARTUP_TASK_ID: &str = "SnaprKapsStartup";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupKind {
    RegistryRun,
    PackageTask,
}

pub fn choose_kind(has_package_identity: bool) -> StartupKind {
    if has_package_identity {
        StartupKind::PackageTask
    } else {
        StartupKind::RegistryRun
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartupState {
    Enabled,
    Disabled,
    DisabledByUser,
    DisabledByPolicy,
    EnabledByPolicy,
    Unavailable(String),
    /// This copy may not start with Windows (a dev build); the text says why and what to do.
    NotForThisBuild(String),
}

pub fn is_checked(state: &StartupState) -> bool {
    matches!(state, StartupState::Enabled | StartupState::EnabledByPolicy)
}

pub fn can_toggle(state: &StartupState) -> bool {
    matches!(state, StartupState::Enabled | StartupState::Disabled)
}

pub fn needs_system_settings_link(state: &StartupState) -> bool {
    matches!(
        state,
        StartupState::DisabledByUser | StartupState::DisabledByPolicy
    )
}

pub fn status_text(state: &StartupState, thai: bool) -> String {
    match state {
        StartupState::Enabled | StartupState::Disabled => String::new(),
        StartupState::DisabledByUser => {
            if thai {
                "ถูกปิดไว้ใน Task Manager หรือหน้า Startup ของ Windows".into()
            } else {
                "Disabled in Task Manager or Windows Startup settings".into()
            }
        }
        StartupState::DisabledByPolicy => {
            if thai {
                "ถูกปิดโดยนโยบายของระบบ ดูได้ใน Task Manager หรือหน้า Startup ของ Windows".into()
            } else {
                "Disabled by system policy; see Task Manager or Windows Startup settings".into()
            }
        }
        StartupState::EnabledByPolicy => {
            if thai {
                "ถูกเปิดบังคับโดยนโยบายของระบบ".into()
            } else {
                "Enabled by system policy".into()
            }
        }
        StartupState::NotForThisBuild(reason) => reason.clone(),
        StartupState::Unavailable(reason) => {
            if thai {
                format!("อ่านสถานะเปิดพร้อม Windows ไม่ได้: {reason}")
            } else {
                format!("Could not read startup status: {reason}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_backend_from_package_identity() {
        assert_eq!(choose_kind(false), StartupKind::RegistryRun);
        assert_eq!(choose_kind(true), StartupKind::PackageTask);
        assert_eq!(RUN_VALUE_NAME, "SnaprKaps");
        assert_eq!(STARTUP_TASK_ID, "SnaprKapsStartup");
    }

    #[test]
    fn reports_toggle_and_messages_for_every_state() {
        assert!(is_checked(&StartupState::Enabled));
        assert!(can_toggle(&StartupState::Enabled));
        assert!(!is_checked(&StartupState::Disabled));
        assert!(can_toggle(&StartupState::Disabled));

        assert!(!is_checked(&StartupState::DisabledByUser));
        assert!(!can_toggle(&StartupState::DisabledByUser));
        assert!(needs_system_settings_link(&StartupState::DisabledByUser));
        assert!(status_text(&StartupState::DisabledByUser, false).contains("Task Manager"));
        assert!(status_text(&StartupState::DisabledByUser, true).contains("Task Manager"));

        assert!(!can_toggle(&StartupState::DisabledByPolicy));
        assert!(needs_system_settings_link(&StartupState::DisabledByPolicy));
        assert!(status_text(&StartupState::DisabledByPolicy, false).contains("Task Manager"));
        assert!(status_text(&StartupState::DisabledByPolicy, true).contains("Task Manager"));

        assert!(is_checked(&StartupState::EnabledByPolicy));
        assert!(!can_toggle(&StartupState::EnabledByPolicy));
        assert!(!status_text(&StartupState::EnabledByPolicy, false).is_empty());
        assert!(!status_text(&StartupState::EnabledByPolicy, true).is_empty());

        let dev = StartupState::NotForThisBuild("dev build".into());
        assert!(!is_checked(&dev) && !can_toggle(&dev) && !needs_system_settings_link(&dev));
        assert_eq!(status_text(&dev, false), "dev build");
        let u = StartupState::Unavailable("access denied".into());
        assert!(!can_toggle(&u));
        assert!(status_text(&u, false).contains("access denied"));
        assert!(status_text(&u, true).contains("access denied"));
    }
}
