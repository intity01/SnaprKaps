//! SnaprKaps's registered shortcuts, as the keyboard hook sees them. Atomics, so the hook never
//! waits.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use snaprkaps_core::capture_keys::{Chord, Modifiers};
use snaprkaps_settings::rebind::SLOTS;

/// `pack`ed keys, 0 = empty.
static KEYS: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
/// The hotkey id registered for each key.
static IDS: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];

/// Takes the registered shortcuts, each with its hotkey id.
pub fn set(keys: [Option<(i32, Chord)>; SLOTS]) {
    for (i, key) in keys.into_iter().enumerate() {
        let (id, packed) = key.map_or((0, 0), |(id, c)| (id as usize, pack(c)));
        IDS[i].store(id, Ordering::SeqCst);
        KEYS[i].store(packed, Ordering::SeqCst);
    }
}

pub(super) fn chords() -> [Chord; SLOTS] {
    std::array::from_fn(|i| unpack(KEYS[i].load(Ordering::SeqCst)))
}

pub(super) fn id(slot: usize) -> usize {
    IDS.get(slot).map_or(0, |id| id.load(Ordering::SeqCst))
}

fn pack(c: Chord) -> u64 {
    let m = c.held;
    let held =
        u64::from(m.ctrl) | u64::from(m.alt) << 1 | u64::from(m.shift) << 2 | u64::from(m.win) << 3;
    held << 32 | u64::from(c.vk)
}

/// An empty slot unpacks to key 0, which no keyboard event has.
fn unpack(v: u64) -> Chord {
    let on = |bit: u32| v & (1 << (32 + bit)) != 0;
    Chord {
        vk: v as u32,
        held: Modifiers {
            ctrl: on(0),
            alt: on(1),
            shift: on(2),
            win: on(3),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_own_shortcut_survives_packing() {
        for bit in 0..4 {
            let chord = Chord {
                vk: 0x2C,
                held: Modifiers {
                    ctrl: bit == 0,
                    alt: bit == 1,
                    shift: bit == 2,
                    win: bit == 3,
                },
            };
            assert_eq!(unpack(pack(chord)), chord);
        }
        assert_eq!(unpack(0).vk, 0);
    }
}
