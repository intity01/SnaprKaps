//! Which copy of SnaprKaps this is: the one the owner uses every day, or a build straight out of
//! cargo's `target` folder. A dev build gets its own lock, data folder and no start-with-Windows,
//! so trying a build never fights the installed copy for shortcuts or settings.

use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// Installed (installer, Store, or `tools/install-local.ps1`).
    Installed,
    /// Run from `…\target\[<triple>\]debug|release\`.
    Dev,
}

impl Channel {
    /// Dev when the exe sits in a `debug` or `release` folder somewhere under a `target` folder.
    pub fn from_exe_path(exe: &Path) -> Self {
        let Some(profile) = exe.parent() else {
            return Self::Installed;
        };
        let is_profile = profile
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("debug") || n.eq_ignore_ascii_case("release"));
        let under_target = profile.ancestors().skip(1).take(2).any(|dir| {
            dir.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.eq_ignore_ascii_case("target"))
        });
        if is_profile && under_target {
            Self::Dev
        } else {
            Self::Installed
        }
    }

    /// Name of the single-instance lock.
    pub const fn mutex_name(self) -> &'static str {
        match self {
            Self::Installed => r"Local\SnaprKaps.single-instance",
            Self::Dev => r"Local\SnaprKaps.dev.single-instance",
        }
    }

    /// Folder name under `%APPDATA%` (settings) and `%LOCALAPPDATA%` (logs).
    pub const fn data_dir_name(self) -> &'static str {
        match self {
            Self::Installed => "SnaprKaps",
            Self::Dev => "SnaprKaps-dev",
        }
    }

    /// Only the installed copy may register itself to start with Windows.
    pub const fn registers_startup(self) -> bool {
        matches!(self, Self::Installed)
    }

    /// Shown next to the app name (tray tooltip) so a dev copy is never mistaken for the real one.
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Installed => "",
            Self::Dev => " (dev)",
        }
    }

    /// Why start-with-Windows is greyed out in a dev build.
    pub fn startup_blocked_reason(self, thai: bool) -> Option<String> {
        match self {
            Self::Installed => None,
            Self::Dev if thai => Some(
                "build ทดลอง (dev) เปิดตอนบูตไม่ได้ ติดตั้งด้วย tools/install-local.ps1 แล้วเปิดจากตัวที่ติดตั้ง"
                    .into(),
            ),
            Self::Dev => Some(
                "Dev builds cannot start with Windows. Install with tools/install-local.ps1 and turn it on there."
                    .into(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn ch(p: &str) -> Channel {
        Channel::from_exe_path(&PathBuf::from(p))
    }

    #[test]
    fn dev_channel_from_path_release_and_debug() {
        assert_eq!(
            ch(r"C:\src\snapr\target\release\SnaprKaps.exe"),
            Channel::Dev
        );
        assert_eq!(ch(r"C:\src\snapr\target\debug\SnaprKaps.exe"), Channel::Dev);
        assert_eq!(
            ch(r"C:\src\snapr\Target\Release\SnaprKaps.exe"),
            Channel::Dev
        );
    }

    #[test]
    fn dev_channel_from_path_with_target_triple() {
        assert_eq!(
            ch(r"C:\src\snapr\target\x86_64-pc-windows-msvc\release\SnaprKaps.exe"),
            Channel::Dev
        );
    }

    #[test]
    fn dev_channel_from_path_installed_locations() {
        assert_eq!(
            ch(r"C:\Users\u\AppData\Local\Programs\SnaprKaps\SnaprKaps.exe"),
            Channel::Installed
        );
        assert_eq!(
            ch(r"C:\Program Files\SnaprKaps\SnaprKaps.exe"),
            Channel::Installed
        );
        // A folder called release that is not under target is not a cargo build.
        assert_eq!(
            ch(r"D:\Downloads\release\SnaprKaps.exe"),
            Channel::Installed
        );
        assert_eq!(ch("SnaprKaps.exe"), Channel::Installed);
    }

    #[test]
    fn dev_channel_from_path_identity_is_separate() {
        let (i, d) = (Channel::Installed, Channel::Dev);
        assert_ne!(i.mutex_name(), d.mutex_name());
        assert_ne!(i.data_dir_name(), d.data_dir_name());
        assert!(i.registers_startup() && !d.registers_startup());
        assert!(i.startup_blocked_reason(false).is_none());
        assert!(d.startup_blocked_reason(true).is_some());
        assert_eq!(d.badge(), " (dev)");
    }
}
