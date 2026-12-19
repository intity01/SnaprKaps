//! Changing the global hotkeys without a gap: every new key is registered first, and the old
//! ones are released only when the caller commits. Windows refuses to register a key twice, so a
//! key SnaprKaps already holds keeps its registration and only moves to its new slot.

use crate::hotkey::Hotkey;

/// Capture, whole screen, same region again, last capture in the editor, record screen.
pub const SLOTS: usize = 5;
/// Ids handed out go from 1 to this: old and new bindings are held together while staged.
const MAX_ID: i32 = SLOTS as i32 * 2;

/// One live registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    pub id: i32,
    pub key: Hotkey,
}

pub type Bindings = [Option<Bound>; SLOTS];

/// New keys registered next to the old ones, waiting for `commit` or `abort`.
#[derive(Debug)]
pub struct Staged {
    old: Bindings,
    new: Bindings,
}

fn holds(set: &Bindings, id: i32) -> bool {
    set.iter().flatten().any(|b| b.id == id)
}

/// Registers every key in `wanted` that is not already held. When a key the user `changed` is
/// refused, the keys registered here are released again, the old ones stay as they were, and
/// that key is returned. A refused key that did not change (another app has held it since
/// before) does not block the others: its slot keeps whatever it held.
pub fn stage(
    old: Bindings,
    wanted: [Option<Hotkey>; SLOTS],
    changed: [bool; SLOTS],
    mut register: impl FnMut(i32, Hotkey) -> bool,
    mut unregister: impl FnMut(i32),
) -> Result<Staged, Hotkey> {
    let held = |key| old.iter().flatten().find(|b| b.key == key).copied();
    let mut new: Bindings = wanted.map(|key| key.and_then(held));
    let mut added: Vec<i32> = Vec::new();
    let mut refused: Vec<usize> = Vec::new();
    for (slot, key) in wanted.into_iter().enumerate() {
        let Some(key) = key.filter(|_| new[slot].is_none()) else {
            continue;
        };
        let free = (1..=MAX_ID).find(|id| !holds(&old, *id) && !added.contains(id));
        match free.filter(|id| register(*id, key)) {
            Some(id) => {
                added.push(id);
                new[slot] = Some(Bound { id, key });
            }
            None if changed[slot] => {
                added.into_iter().for_each(&mut unregister);
                return Err(key);
            }
            None => refused.push(slot),
        }
    }
    // For example the default key used because the chosen one was taken at startup.
    for slot in refused {
        new[slot] = old[slot].filter(|b| !holds(&new, b.id));
    }
    Ok(Staged { old, new })
}

impl Staged {
    /// Releases the old keys that are no longer wanted and returns the new bindings.
    pub fn commit(self, mut unregister: impl FnMut(i32)) -> Bindings {
        for b in self.old.iter().flatten() {
            if !holds(&self.new, b.id) {
                unregister(b.id);
            }
        }
        self.new
    }

    /// Releases the keys `stage` added and returns the old bindings, which never stopped
    /// working.
    pub fn abort(self, mut unregister: impl FnMut(i32)) -> Bindings {
        for b in self.new.iter().flatten() {
            if !holds(&self.old, b.id) {
                unregister(b.id);
            }
        }
        self.old
    }
}
