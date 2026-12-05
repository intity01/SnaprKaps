//! Validation rules for global, capture-bar and editor shortcuts.

use crate::hotkey::{global_alone_ok, Hotkey, VK_DELETE, VK_ESCAPE, VK_PRINT_SCREEN, VK_TAB};
use crate::{qualified_label, Settings};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutIssueKind {
    WindowsReserved(&'static str),
    GlobalSingleKeyNotAllowed,
    Duplicate {
        other_field: &'static str,
    },
    TakenByOtherApp,
    /// Plain Esc always cancels the overlay, so no other bar action can use it.
    EscAlwaysCancels,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortcutIssue {
    pub field: &'static str,
    pub kind: ShortcutIssueKind,
}

/// Known Windows-reserved global shortcuts that cannot be reliably registered.
pub fn windows_reserved(k: Hotkey) -> Option<&'static str> {
    if k.win && k.shift && k.vk == b'S' as u32 {
        return Some("Win+Shift+S (Snipping Tool)");
    }
    if k.win && k.shift && k.vk == b'R' as u32 {
        return Some("Win+Shift+R (Snipping Tool)");
    }
    if k.ctrl && k.alt && !k.shift && !k.win && k.vk == VK_DELETE {
        return Some("Ctrl+Alt+Delete");
    }
    if k.ctrl && k.shift && !k.alt && !k.win && k.vk == VK_ESCAPE {
        return Some("Ctrl+Shift+Esc");
    }
    if k.alt && !k.ctrl && !k.win && (k.vk == VK_TAB || k.vk == 0x73) {
        return Some("Alt+Tab / Alt+F4");
    }
    if k.win && !k.ctrl && !k.alt && !k.shift {
        let name = match k.vk {
            v if v == b'L' as u32 => Some("Win+L (Lock)"),
            v if v == b'D' as u32 => Some("Win+D (Desktop)"),
            v if v == b'E' as u32 => Some("Win+E (Explorer)"),
            v if v == b'R' as u32 => Some("Win+R (Run)"),
            v if v == b'I' as u32 => Some("Win+I (Settings)"),
            v if v == b'A' as u32 => Some("Win+A (Quick Settings)"),
            v if v == b'N' as u32 => Some("Win+N (Notifications)"),
            v if v == b'X' as u32 => Some("Win+X (Quick Link)"),
            v if v == VK_TAB => Some("Win+Tab (Task View)"),
            _ => None,
        };
        if name.is_some() {
            return name;
        }
    }
    None
}

/// Whether `k` is plain `PrintScreen`, which needs an advisory about Windows' Print Screen toggle.
pub fn printscreen_advisory(k: Hotkey) -> bool {
    k.vk == VK_PRINT_SCREEN && !k.ctrl && !k.alt && !k.shift && !k.win
}

pub fn global_entries(s: &Settings) -> Vec<(&'static str, Hotkey)> {
    let mut out = vec![("hotkey", s.hotkey)];
    if let Some(k) = s.hotkey_fullscreen {
        out.push(("hotkey_fullscreen", k));
    }
    if let Some(k) = s.hotkey_repeat {
        out.push(("hotkey_repeat", k));
    }
    if let Some(k) = s.hotkey_last_editor {
        out.push(("hotkey_last_editor", k));
    }
    if let Some(k) = s.hotkey_record {
        out.push(("hotkey_record", k));
    }
    out
}

/// Checks global, capture-bar and editor shortcuts for reserved keys, single-key globals,
/// within-scope duplicates, and collisions with any active global hotkey.
pub fn validate_all(s: &Settings) -> Vec<ShortcutIssue> {
    let mut issues = Vec::new();
    let globals = global_entries(s);
    for (i, &(field, key)) in globals.iter().enumerate() {
        if let Some(name) = windows_reserved(key) {
            issues.push(ShortcutIssue {
                field,
                kind: ShortcutIssueKind::WindowsReserved(name),
            });
        }
        if !(key.ctrl || key.alt || key.win || global_alone_ok(key.vk)) {
            issues.push(ShortcutIssue {
                field,
                kind: ShortcutIssueKind::GlobalSingleKeyNotAllowed,
            });
        }
        for &(other_field, other_key) in globals.iter().skip(i + 1) {
            if key == other_key {
                issues.push(ShortcutIssue {
                    field: other_field,
                    kind: ShortcutIssueKind::Duplicate { other_field: field },
                });
            }
        }
    }
    let bar = s.bar_keys.assigned();
    check_scoped(&bar, &globals, &mut issues);
    for &(field, key) in &bar {
        if field != "bar_keys.cancel" && key == Hotkey::plain(VK_ESCAPE) {
            // The duplicate report against `cancel` would say the same thing less clearly.
            issues.retain(|i| i.field != field);
            issues.push(ShortcutIssue {
                field,
                kind: ShortcutIssueKind::EscAlwaysCancels,
            });
        }
    }
    check_scoped(&s.editor_keys.entries(), &globals, &mut issues);
    issues
}

fn check_scoped(
    entries: &[(&'static str, Hotkey)],
    globals: &[(&'static str, Hotkey)],
    issues: &mut Vec<ShortcutIssue>,
) {
    for (i, &(field, key)) in entries.iter().enumerate() {
        if let Some(&(g_field, _)) = globals.iter().find(|&&(_, gk)| gk == key) {
            issues.push(ShortcutIssue {
                field,
                kind: ShortcutIssueKind::Duplicate {
                    other_field: g_field,
                },
            });
        }
        for &(other_field, other_key) in entries.iter().skip(i + 1) {
            if key == other_key {
                issues.push(ShortcutIssue {
                    field: other_field,
                    kind: ShortcutIssueKind::Duplicate { other_field: field },
                });
            }
        }
    }
}

pub fn issue_message(issue: &ShortcutIssue, thai: bool) -> String {
    match issue.kind {
        ShortcutIssueKind::WindowsReserved(name) => {
            if thai {
                format!("Windows ใช้ปุ่มนี้อยู่ ({name})")
            } else {
                format!("Windows reserves this shortcut ({name})")
            }
        }
        ShortcutIssueKind::GlobalSingleKeyNotAllowed => {
            if thai {
                "ปุ่มลัดหลักต้องมี Ctrl, Alt หรือ Win (ยกเว้น PrintScreen, Pause, F13–F24)".into()
            } else {
                "Global shortcuts need Ctrl, Alt, or Win (except PrintScreen, Pause, F13–F24)"
                    .into()
            }
        }
        ShortcutIssueKind::Duplicate { other_field } => {
            let other_field = qualified_label(other_field, thai);
            if thai {
                format!("ซ้ำกับ {other_field}")
            } else {
                format!("Duplicates {other_field}")
            }
        }
        ShortcutIssueKind::EscAlwaysCancels => {
            if thai {
                "Esc ใช้ยกเลิกเสมอ เลือกปุ่มอื่น".into()
            } else {
                "Esc always cancels; choose another key".into()
            }
        }
        ShortcutIssueKind::TakenByOtherApp => {
            if thai {
                "แอปอื่นใช้ปุ่มนี้อยู่".into()
            } else {
                "Used by another app".into()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_have_no_shortcut_issues() {
        assert!(validate_all(&Settings::default()).is_empty());
    }

    #[test]
    fn catches_windows_reserved_and_single_key_global() {
        let s = Settings {
            hotkey: Hotkey {
                ctrl: false,
                alt: false,
                shift: true,
                win: true,
                vk: b'S' as u32,
            },
            hotkey_fullscreen: Some(Hotkey::plain(b'F' as u32)),
            ..Default::default()
        };
        let issues = validate_all(&s);
        assert!(issues.iter().any(
            |i| i.field == "hotkey" && matches!(i.kind, ShortcutIssueKind::WindowsReserved(_))
        ));
        assert!(issues.iter().any(|i| i.field == "hotkey_fullscreen"
            && i.kind == ShortcutIssueKind::GlobalSingleKeyNotAllowed));
    }

    #[test]
    fn catches_duplicates_within_scope_and_against_global() {
        let mut s = Settings::default();
        s.hotkey_repeat = Some(s.hotkey);
        s.bar_keys.window = s.bar_keys.region;
        s.editor_keys.pen = s.editor_keys.arrow;
        s.editor_keys.save = s.hotkey;
        let issues = validate_all(&s);
        assert!(issues.iter().any(|i| i.field == "hotkey_repeat"
            && matches!(
                i.kind,
                ShortcutIssueKind::Duplicate {
                    other_field: "hotkey"
                }
            )));
        assert!(issues.iter().any(|i| i.field == "bar_keys.window"
            && matches!(
                i.kind,
                ShortcutIssueKind::Duplicate {
                    other_field: "bar_keys.region"
                }
            )));
        assert!(issues.iter().any(|i| i.field == "editor_keys.pen"
            && matches!(
                i.kind,
                ShortcutIssueKind::Duplicate {
                    other_field: "editor_keys.arrow"
                }
            )));
        assert!(issues.iter().any(|i| i.field == "editor_keys.save"
            && matches!(
                i.kind,
                ShortcutIssueKind::Duplicate {
                    other_field: "hotkey"
                }
            )));
    }

    #[test]
    fn plain_esc_is_only_for_cancelling_the_bar() {
        let mut s = Settings::default();
        s.bar_keys.cancel = Hotkey::plain(b'Q' as u32);
        s.bar_keys.hide = Hotkey::plain(VK_ESCAPE);
        let issues = validate_all(&s);
        assert_eq!(
            issues,
            vec![ShortcutIssue {
                field: "bar_keys.hide",
                kind: ShortcutIssueKind::EscAlwaysCancels,
            }]
        );
        // The editor's own Esc (deselect) is not touched.
        assert!(validate_all(&Settings::default()).is_empty());
    }

    #[test]
    fn printscreen_advisory_flags_only_plain_printscreen() {
        assert!(printscreen_advisory(Hotkey::plain(VK_PRINT_SCREEN)));
        assert!(!printscreen_advisory(Hotkey::ctrl(b'S')));
        assert!(!printscreen_advisory(Hotkey {
            alt: true,
            ..Hotkey::plain(VK_PRINT_SCREEN)
        }));
    }
}
