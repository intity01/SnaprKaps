use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::hotkey::Hotkey;
use crate::rebind::{stage, Bindings, Bound, SLOTS};

/// What Windows holds: id to key, plus keys another app owns.
#[derive(Default)]
struct Os {
    held: BTreeMap<i32, Hotkey>,
    taken: Vec<Hotkey>,
    log: Vec<String>,
}

/// Every slot was changed by the user.
const ALL: [bool; SLOTS] = [true; SLOTS];

fn key(text: &str) -> Hotkey {
    Hotkey::parse(text).expect("test hotkey")
}

fn setup(keys: [&str; 2]) -> (RefCell<Os>, Bindings) {
    let mut os = Os::default();
    let mut old: Bindings = [None; SLOTS];
    for (i, text) in keys.into_iter().enumerate() {
        let id = i as i32 + 1;
        os.held.insert(id, key(text));
        old[i] = Some(Bound { id, key: key(text) });
    }
    (RefCell::new(os), old)
}

fn register(os: &RefCell<Os>) -> impl FnMut(i32, Hotkey) -> bool + '_ {
    move |id, k| {
        let mut os = os.borrow_mut();
        if os.taken.contains(&k) || os.held.values().any(|h| *h == k) {
            return false;
        }
        os.log.push(format!("+{}", k.label()));
        os.held.insert(id, k).is_none()
    }
}

fn unregister(os: &RefCell<Os>) -> impl FnMut(i32) + '_ {
    move |id| {
        let mut os = os.borrow_mut();
        if let Some(k) = os.held.remove(&id) {
            os.log.push(format!("-{}", k.label()));
        }
    }
}

#[test]
fn new_keys_are_registered_before_old_ones_are_released() {
    let (os, old) = setup(["Ctrl+Alt+S", "Ctrl+Alt+F"]);
    let wanted = [
        Some(key("Ctrl+Alt+G")),
        Some(key("Ctrl+Alt+F")),
        None,
        None,
        None,
    ];
    let staged = stage(old, wanted, ALL, register(&os), unregister(&os)).expect("free keys");
    assert_eq!(os.borrow().held.len(), 3, "old key still held while staged");
    let new = staged.commit(unregister(&os));
    assert_eq!(os.borrow().log, ["+Ctrl+Alt+G", "-Ctrl+Alt+S"]);
    assert_eq!(new[1], old[1], "an unchanged key is not re-registered");
}

#[test]
fn a_refused_key_leaves_every_old_key_working() {
    let (os, old) = setup(["Ctrl+Alt+S", "Ctrl+Alt+F"]);
    os.borrow_mut().taken.push(key("Ctrl+Alt+H"));
    let wanted = [
        Some(key("Ctrl+Alt+G")),
        Some(key("Ctrl+Alt+H")),
        None,
        None,
        None,
    ];
    let refused = stage(old, wanted, ALL, register(&os), unregister(&os)).expect_err("taken");
    assert_eq!(refused, key("Ctrl+Alt+H"));
    assert_eq!(os.borrow().log, ["+Ctrl+Alt+G", "-Ctrl+Alt+G"]);
    assert_eq!(os.borrow().held.len(), 2);
}

#[test]
fn abort_releases_only_the_added_keys() {
    let (os, old) = setup(["Ctrl+Alt+S", "Ctrl+Alt+F"]);
    let wanted = [Some(key("Ctrl+Alt+G")), None, None, None, None];
    let staged = stage(old, wanted, ALL, register(&os), unregister(&os)).expect("free keys");
    assert_eq!(staged.abort(unregister(&os)), old);
    assert_eq!(os.borrow().log, ["+Ctrl+Alt+G", "-Ctrl+Alt+G"]);
}

#[test]
fn swapped_keys_move_between_slots() {
    let (os, old) = setup(["Ctrl+Alt+S", "Ctrl+Alt+F"]);
    let wanted = [
        Some(key("Ctrl+Alt+F")),
        Some(key("Ctrl+Alt+S")),
        None,
        None,
        None,
    ];
    let staged = stage(old, wanted, ALL, register(&os), unregister(&os)).expect("own keys");
    let new = staged.commit(unregister(&os));
    assert!(os.borrow().log.is_empty());
    assert_eq!((new[0], new[1]), (old[1], old[0]));
}

#[test]
fn an_unchanged_key_that_cannot_be_registered_blocks_nothing() {
    let (os, old) = setup(["Ctrl+Alt+S", "Ctrl+Alt+F"]);
    // Slot 0 holds a stand-in because the chosen key was taken at startup; slot 2 holds none.
    os.borrow_mut().taken.push(key("Ctrl+Alt+X"));
    os.borrow_mut().taken.push(key("Ctrl+Alt+Y"));
    let wanted = [
        Some(key("Ctrl+Alt+X")),
        Some(key("Ctrl+Alt+G")),
        Some(key("Ctrl+Alt+Y")),
        None,
        None,
    ];
    let changed = [false, true, false, false, false];
    let staged = stage(old, wanted, changed, register(&os), unregister(&os)).expect("saves");
    let new = staged.commit(unregister(&os));
    assert_eq!(new[0], old[0], "the stand-in keeps working");
    assert_eq!(new[1].map(|b| b.key), Some(key("Ctrl+Alt+G")));
    assert_eq!(new[2], None);
    assert_eq!(os.borrow().held.len(), 2);
}

#[test]
fn a_stand_in_moved_to_another_slot_is_not_held_twice() {
    let (os, old) = setup(["Ctrl+Alt+S", "Ctrl+Alt+F"]);
    os.borrow_mut().taken.push(key("Ctrl+Alt+X"));
    let wanted = [
        Some(key("Ctrl+Alt+X")),
        Some(key("Ctrl+Alt+S")),
        None,
        None,
        None,
    ];
    let changed = [false, true, false, false, false];
    let staged = stage(old, wanted, changed, register(&os), unregister(&os)).expect("saves");
    let new = staged.commit(unregister(&os));
    assert_eq!((new[0], new[1]), (None, old[0]));
}
