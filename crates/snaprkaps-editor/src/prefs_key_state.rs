//! Runtime state for Shortcut Manager (recording, Try polling, and probe conflicts).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use snaprkaps_settings::hotkey::global_alone_ok;
use snaprkaps_settings::{
    issue_message, Hotkey, KeyScope, Settings, ShortcutIssue, ShortcutIssueKind,
};

use crate::prefs_bridge::PrefsHost;
use crate::prefs_slots::{get_slot, set_slot, KeySlot, GLOBAL_ROWS};
use crate::win::RawKey;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Probe {
    Taken,
    Unknown,
}

#[derive(Default)]
pub struct KeyManagerState {
    pub recording: Option<KeySlot>,
    pub try_slot: Option<KeySlot>,
    pub try_heard_at: Option<(KeySlot, Instant)>,
    /// Global keys that are not known to be free.
    pub conflicts: HashMap<KeySlot, Probe>,
    pub record_error: Option<String>,
    /// The settings as they were before "Reset all shortcuts", for its Undo.
    pub before_reset: Option<Box<Settings>>,
    /// The fold open on the Shortcuts tab, at most one.
    pub open: Option<KeyScope>,
}

impl KeyManagerState {
    pub fn reset_all(&mut self, settings: &mut Settings, host: &PrefsHost) {
        self.before_reset = Some(Box::new(settings.clone()));
        copy_shortcuts(&Settings::default(), settings);
        self.shortcuts_replaced(settings, host);
    }

    /// Whether the last reset can still be undone. A shortcut set after it ends the offer, so
    /// Undo never throws that one away.
    pub fn can_undo_reset(&mut self, settings: &Settings) -> bool {
        if !all_default(settings) {
            self.before_reset = None;
        }
        self.before_reset.is_some()
    }

    /// Puts back the shortcuts only; other settings changed since the reset stay.
    pub fn undo_reset(&mut self, settings: &mut Settings, host: &PrefsHost) {
        if let Some(before) = self.before_reset.take() {
            copy_shortcuts(&before, settings);
            self.shortcuts_replaced(settings, host);
        }
    }

    fn shortcuts_replaced(&mut self, settings: &Settings, host: &PrefsHost) {
        self.stop_listening(host);
        self.refresh_probes(settings, host);
    }

    /// Ends recording and trying a key; nothing happens when neither is going on.
    pub fn stop_listening(&mut self, host: &PrefsHost) {
        self.recording = None;
        self.record_error = None;
        if self.try_slot.take().is_some() {
            (host.arm_try)(None);
        }
    }

    /// Starts listening for the new key of `slot`, or stops when it already listens.
    pub fn toggle_recording(&mut self, slot: KeySlot, host: &PrefsHost) {
        self.recording = (self.recording != Some(slot)).then_some(slot);
        self.record_error = None;
        self.try_slot = None;
        (host.arm_try)(None);
    }

    /// Starts waiting for `key` to be pressed, or stops when it already waits.
    pub fn toggle_try(&mut self, slot: KeySlot, key: Hotkey, host: &PrefsHost) {
        self.recording = None;
        self.try_heard_at = None;
        let start = self.try_slot != Some(slot);
        self.try_slot = start.then_some(slot);
        (host.arm_try)(start.then_some(key));
    }

    /// Opens one fold and closes the other; a key recorded in a closed one stops.
    pub fn toggle_fold(&mut self, scope: KeyScope) {
        self.open = (self.open != Some(scope)).then_some(scope);
        if self
            .recording
            .is_some_and(|s| s.scope() != KeyScope::Global)
        {
            self.recording = None;
            self.record_error = None;
        }
    }

    pub fn refresh_probes(&mut self, settings: &Settings, host: &PrefsHost) {
        self.conflicts.clear();
        for &slot in GLOBAL_ROWS {
            if let Some(hk) = get_slot(settings, slot) {
                let probe = match (host.probe_hotkey)(hk) {
                    Some(true) => continue,
                    Some(false) => Probe::Taken,
                    None => Probe::Unknown,
                };
                self.conflicts.insert(slot, probe);
            }
        }
    }

    pub fn poll(&mut self, host: &PrefsHost) {
        if self.try_slot.is_some() && (host.take_try_heard)() {
            if let Some(s) = self.try_slot.take() {
                self.try_heard_at = Some((s, Instant::now()));
                // Releases the tried key and lets the capture-key replacement resume.
                (host.arm_try)(None);
            }
        }
        if let Some((_, t)) = self.try_heard_at {
            if t.elapsed() > Duration::from_secs(3) {
                self.try_heard_at = None;
            }
        }
    }

    pub fn process_raw_keys(
        &mut self,
        raw: &[RawKey],
        settings: &mut Settings,
        host: &PrefsHost,
        thai: bool,
    ) {
        let Some(slot) = self.recording else { return };
        let Some(rk) = raw.first().copied() else {
            return;
        };
        if rk.vk == 0x1B
            && !rk.ctrl
            && !rk.alt
            && !rk.shift
            && !rk.win
            && slot.scope() == KeyScope::Global
        {
            self.recording = None;
            self.record_error = None;
            return;
        }
        let candidate = Hotkey {
            ctrl: rk.ctrl,
            alt: rk.alt,
            shift: rk.shift,
            win: rk.win,
            vk: rk.vk as u32,
        };
        match Hotkey::parse_in(&candidate.label(), slot.scope()) {
            Ok(hk) => {
                set_slot(settings, slot, hk);
                self.recording = None;
                self.record_error = None;
                self.try_heard_at = None;
                self.refresh_probes(settings, host);
            }
            Err(_) => self.record_error = Some(refusal(candidate, slot.scope(), thai)),
        }
    }
}

fn copy_shortcuts(from: &Settings, to: &mut Settings) {
    to.hotkey = from.hotkey;
    to.hotkey_fullscreen = from.hotkey_fullscreen;
    to.hotkey_repeat = from.hotkey_repeat;
    to.hotkey_last_editor = from.hotkey_last_editor;
    to.hotkey_record = from.hotkey_record;
    to.bar_keys = from.bar_keys.clone();
    to.editor_keys = from.editor_keys.clone();
}

/// Whether every shortcut is the one SnaprKaps starts with.
pub fn all_default(settings: &Settings) -> bool {
    let mut reset = settings.clone();
    copy_shortcuts(&Settings::default(), &mut reset);
    reset == *settings
}

/// Why a pressed combination cannot be recorded.
fn refusal(key: Hotkey, scope: KeyScope, thai: bool) -> String {
    let needs_modifier =
        scope == KeyScope::Global && !(key.ctrl || key.alt || key.win || global_alone_ok(key.vk));
    if needs_modifier {
        let issue = ShortcutIssue {
            field: "hotkey",
            kind: ShortcutIssueKind::GlobalSingleKeyNotAllowed,
        };
        return issue_message(&issue, thai);
    }
    if thai {
        "ใช้ปุ่มนี้ไม่ได้ ลองปุ่มอื่น".into()
    } else {
        "This key cannot be used; try another.".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs_slots::{clear_slot, default_slot, BAR_ROWS, EDITOR_ROWS};

    fn key(text: &str, scope: KeyScope) -> Hotkey {
        Hotkey::parse_in(text, scope).unwrap()
    }

    /// Every slot holds something else than its default.
    fn all_changed() -> Settings {
        let mut s = Settings::default();
        for &slot in GLOBAL_ROWS.iter().chain(BAR_ROWS).chain(EDITOR_ROWS) {
            if slot.is_optional() && default_slot(slot).is_some() {
                clear_slot(&mut s, slot);
            } else {
                set_slot(&mut s, slot, key("Ctrl+Alt+F9", slot.scope()));
            }
        }
        s
    }

    #[test]
    fn undo_brings_back_every_shortcut_and_leaves_the_rest() {
        let host = crate::fields::tests::host();
        let mut km = KeyManagerState::default();
        let before = all_changed();
        let mut s = before.clone();
        assert!(!km.can_undo_reset(&s));

        km.reset_all(&mut s, &host);
        assert_eq!(s, Settings::default());
        assert!(all_default(&s) && km.can_undo_reset(&s));

        s.autosave = !s.autosave;
        assert!(km.can_undo_reset(&s));
        km.undo_reset(&mut s, &host);
        let mut expected = before;
        expected.autosave = !expected.autosave;
        assert_eq!(s, expected);
        assert!(!km.can_undo_reset(&s));
    }

    #[test]
    fn a_shortcut_set_after_the_reset_ends_the_undo() {
        let host = crate::fields::tests::host();
        let mut km = KeyManagerState::default();
        let mut s = all_changed();
        km.reset_all(&mut s, &host);
        set_slot(
            &mut s,
            KeySlot::Hotkey,
            key("Ctrl+Alt+F8", KeyScope::Global),
        );
        assert!(!km.can_undo_reset(&s));
        set_slot(&mut s, KeySlot::Hotkey, Settings::default().hotkey);
        assert!(!km.can_undo_reset(&s));
    }
}
