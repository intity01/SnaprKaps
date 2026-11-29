//! Runtime state for Shortcut Manager (recording, Try polling, and probe conflicts).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use snapr_settings::{Hotkey, KeyScope, Settings};

use crate::prefs_bridge::PrefsHost;
use crate::prefs_slots::{get_slot, set_slot, KeySlot, GLOBAL_ROWS};
use crate::win::RawKey;

#[derive(Default)]
pub struct KeyManagerState {
    pub recording: Option<KeySlot>,
    pub try_slot: Option<KeySlot>,
    pub try_heard_at: Option<(KeySlot, Instant)>,
    pub conflicts: HashMap<KeySlot, bool>,
    pub record_error: Option<String>,
}

impl KeyManagerState {
    pub fn refresh_probes(&mut self, settings: &Settings, host: &PrefsHost) {
        self.conflicts.clear();
        for &(slot, _, _) in GLOBAL_ROWS {
            if let Some(hk) = get_slot(settings, slot) {
                if !(host.probe_hotkey)(hk) {
                    self.conflicts.insert(slot, true);
                }
            }
        }
    }

    pub fn poll(&mut self, host: &PrefsHost) {
        if self.try_slot.is_some() && (host.take_try_heard)() {
            if let Some(s) = self.try_slot.take() {
                self.try_heard_at = Some((s, Instant::now()));
            }
        }
        if let Some((_, t)) = self.try_heard_at {
            if t.elapsed() > Duration::from_secs(3) {
                self.try_heard_at = None;
            }
        }
    }

    pub fn process_raw_keys(&mut self, raw: &[RawKey], settings: &mut Settings, host: &PrefsHost) {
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
            Err(e) => self.record_error = Some(e),
        }
    }
}
