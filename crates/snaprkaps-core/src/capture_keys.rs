//! Which key presses SnaprKaps takes from Windows when it replaces the Windows capture keys, and
//! what each does. The caller (the keyboard hook) supplies the modifiers held right now, so no
//! state can go stale apart from the keys whose press was taken.

use std::collections::BTreeMap;

pub const VK_SNAPSHOT: u32 = 0x2C;
pub const VK_S: u32 = 0x53;
/// A held key repeats well within this; a later press is a new one even if its release was
/// never seen (for example it happened over an elevated window).
const REPEAT_MS: u32 = 1500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureKey {
    /// PrintScreen or Win+Shift+S: the capture bar.
    Bar,
    /// Alt+PrintScreen: the window in front.
    ActiveWindow,
    /// Win+PrintScreen: every screen, saved to a file.
    SaveAllScreens,
    /// One of the keys above that the user set as SnaprKaps's own shortcut: the one at this place
    /// in `own`.
    Own(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Not ours: everyone else gets it.
    Pass,
    /// Kept from everyone else.
    Take {
        /// What to do; `None` for a repeat or a release.
        action: Option<CaptureKey>,
        /// The Windows key or Alt is held: send another key, so releasing it does not open the
        /// Start menu or the front window's menu.
        mask_modifier: bool,
    },
}

const KEPT: Verdict = Verdict::Take {
    action: None,
    mask_modifier: false,
};

/// A key with the modifiers held for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub vk: u32,
    pub held: Modifiers,
}

fn combination(vk: u32, m: Modifiers) -> Option<CaptureKey> {
    if m.ctrl {
        return None;
    }
    match vk {
        VK_S if m.win && m.shift && !m.alt => Some(CaptureKey::Bar),
        VK_SNAPSHOT if m.shift => None,
        VK_SNAPSHOT => match (m.win, m.alt) {
            (false, false) => Some(CaptureKey::Bar),
            (false, true) => Some(CaptureKey::ActiveWindow),
            (true, false) => Some(CaptureKey::SaveAllScreens),
            (true, true) => None,
        },
        _ => None,
    }
}

/// Keys whose press was taken, with the time of their latest press.
#[derive(Debug, Default)]
pub struct KeyFilter {
    taken: BTreeMap<u32, u32>,
}

impl KeyFilter {
    /// Judges one key event at `time` (milliseconds, wrapping). A release is taken only when
    /// its press was, so no window is left thinking a key is still down. A capture key that is
    /// also one of SnaprKaps's `own` shortcuts is taken for that shortcut: letting it pass would
    /// let Windows' own handling of the key win.
    pub fn feed(
        &mut self,
        vk: u32,
        down: bool,
        time: u32,
        held: Modifiers,
        own: &[Chord],
    ) -> Verdict {
        if !down {
            return match self.taken.remove(&vk) {
                Some(_) => KEPT,
                None => Verdict::Pass,
            };
        }
        if let Some(pressed) = self.taken.get(&vk).copied() {
            if time.wrapping_sub(pressed) <= REPEAT_MS {
                self.taken.insert(vk, time);
                return KEPT;
            }
            self.taken.remove(&vk);
        }
        match combination(vk, held) {
            Some(replacement) => {
                let chord = Chord { vk, held };
                let mine = own.iter().position(|c| *c == chord);
                let action = mine.map_or(replacement, CaptureKey::Own);
                self.taken.insert(vk, time);
                Verdict::Take {
                    action: Some(action),
                    mask_modifier: held.win || held.alt,
                }
            }
            None => Verdict::Pass,
        }
    }
}

#[cfg(test)]
#[path = "capture_keys_tests.rs"]
mod tests;
