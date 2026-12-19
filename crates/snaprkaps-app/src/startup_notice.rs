//! The one box shown at start when something did not work: what happened, why (when it is
//! known), and what to do next, with a Yes button that does it.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeAction {
    /// End the old `snapr.exe`, then register the shortcuts again.
    CloseOldVersion,
    /// Open Settings on the Shortcuts tab.
    OpenSettings,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub action: NoticeAction,
}

pub struct StartupFacts<'a> {
    /// Lines already worded for the user (settings that were not used, shortcuts not taken).
    pub problems: &'a [String],
    /// The settings file, as shown to the user.
    pub file: &'a str,
    pub shortcut_failed: bool,
    pub old_version_running: bool,
    pub thai: bool,
}

/// `None` when there is nothing to tell.
pub fn compose(f: &StartupFacts) -> Option<Notice> {
    if f.problems.is_empty() {
        return None;
    }
    let t = |th: &str, en: &str| {
        if f.thai {
            th.to_string()
        } else {
            en.to_string()
        }
    };
    let head = if f.shortcut_failed {
        t(
            "SnaprKaps ใช้ปุ่มลัดบางปุ่มไม่ได้",
            "SnaprKaps could not use some shortcuts",
        )
    } else if f.thai {
        format!("ค่าบางข้อใน {} ใช้ไม่ได้ จึงใช้ค่าเริ่มต้นแทน", f.file)
    } else {
        format!(
            "Some settings in {} were not used; defaults are used instead",
            f.file
        )
    };
    let list: Vec<String> = f.problems.iter().map(|p| format!("• {p}")).collect();
    let (why, next, action) = if f.shortcut_failed && f.old_version_running {
        (
            t(
                "สาเหตุ: SnaprKaps รุ่นเก่า (snapr.exe) ยังเปิดอยู่ และจองปุ่มลัดเดียวกันไว้",
                "Why: the old version of SnaprKaps (snapr.exe) is still running and holds the same shortcuts.",
            ),
            t(
                "กด ใช่ (Yes) เพื่อปิดรุ่นเก่าแล้วลองใหม่ · กด ไม่ใช่ (No) เพื่อปล่อยไว้",
                "Press Yes to close the old version and try again · No to leave it.",
            ),
            NoticeAction::CloseOldVersion,
        )
    } else if f.shortcut_failed {
        (
            t(
                "สาเหตุ: มีโปรแกรมอื่นจองปุ่มนี้ไว้ก่อน (Windows ไม่บอกว่าเป็นโปรแกรมไหน)",
                "Why: another program took the key first (Windows does not say which one).",
            ),
            t(
                "กด ใช่ (Yes) เพื่อเปิด ตั้งค่า > ปุ่มลัด แล้วเลือกปุ่มอื่น · ระหว่างนี้จับภาพจากไอคอนใน tray ได้",
                "Press Yes to open Settings > Shortcuts and pick another key · meanwhile, capture from the tray icon.",
            ),
            NoticeAction::OpenSettings,
        )
    } else {
        (
            String::new(),
            t(
                "กด ใช่ (Yes) เพื่อเปิดตั้งค่า แล้วกด บันทึก เพื่อเขียนไฟล์ใหม่ให้ถูกต้อง",
                "Press Yes to open Settings, then Save to write a correct file.",
            ),
            NoticeAction::OpenSettings,
        )
    };
    let mut parts = vec![head, list.join("\n")];
    if !why.is_empty() {
        parts.push(why);
    }
    parts.push(next);
    Some(Notice {
        text: parts.join("\n\n"),
        action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn facts(problems: &[String], shortcut: bool, old: bool, thai: bool) -> Option<Notice> {
        compose(&StartupFacts {
            problems,
            file: "settings.toml",
            shortcut_failed: shortcut,
            old_version_running: old,
            thai,
        })
    }

    #[test]
    fn startup_notice_has_next_step_in_every_case() {
        let p = vec!["Ctrl+Alt+S is already used by another app.".to_string()];
        for thai in [false, true] {
            for (shortcut, old) in [(true, true), (true, false), (false, false)] {
                let n = facts(&p, shortcut, old, thai).expect("a notice");
                let yes = if thai {
                    "กด ใช่ (Yes)"
                } else {
                    "Press Yes"
                };
                assert!(n.text.contains(yes), "no next step: {}", n.text);
                assert!(n.text.contains(&p[0]), "lost the problem line");
            }
        }
    }

    #[test]
    fn startup_notice_has_next_step_names_the_old_version() {
        let p = vec!["x".to_string()];
        let n = facts(&p, true, true, false).expect("notice");
        assert_eq!(n.action, NoticeAction::CloseOldVersion);
        assert!(n.text.contains("snapr.exe"));
        let n = facts(&p, true, false, true).expect("notice");
        assert_eq!(n.action, NoticeAction::OpenSettings);
        assert!(n.text.contains("ตั้งค่า > ปุ่มลัด"));
    }

    #[test]
    fn startup_notice_has_next_step_only_when_needed() {
        assert!(facts(&[], true, true, false).is_none());
        // The old version running is not a reason to speak up when every shortcut worked.
        let p = vec!["bad value".to_string()];
        let n = facts(&p, false, true, false).expect("notice");
        assert_eq!(n.action, NoticeAction::OpenSettings);
        assert!(!n.text.contains("snapr.exe"));
    }
}
