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
}

impl KeyManagerState {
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
