use super::*;

const NONE: Modifiers = Modifiers {
    ctrl: false,
    alt: false,
    shift: false,
    win: false,
};
const WIN: Modifiers = Modifiers { win: true, ..NONE };
const ALT: Modifiers = Modifiers { alt: true, ..NONE };
const WIN_SHIFT: Modifiers = Modifiers {
    win: true,
    shift: true,
    ..NONE
};

fn first(vk: u32, held: Modifiers) -> Verdict {
    KeyFilter::default().feed(vk, true, 10, held, &[])
}

fn took(action: CaptureKey, mask_modifier: bool) -> Verdict {
    Verdict::Take {
        action: Some(action),
        mask_modifier,
    }
}

#[test]
fn the_four_capture_combinations_are_taken() {
    assert_eq!(first(VK_SNAPSHOT, NONE), took(CaptureKey::Bar, false));
    assert_eq!(first(VK_S, WIN_SHIFT), took(CaptureKey::Bar, true));
    assert_eq!(
        first(VK_SNAPSHOT, ALT),
        took(CaptureKey::ActiveWindow, true)
    );
    assert_eq!(
        first(VK_SNAPSHOT, WIN),
        took(CaptureKey::SaveAllScreens, true)
    );
}

#[test]
fn everything_else_passes() {
    let ctrl = Modifiers { ctrl: true, ..NONE };
    let shift = Modifiers {
        shift: true,
        ..NONE
    };
    let win_alt = Modifiers { alt: true, ..WIN };
    let all = Modifiers {
        ctrl: true,
        ..WIN_SHIFT
    };
    for (vk, held) in [
        (VK_S, NONE),
        (VK_S, WIN),
        (VK_S, shift),
        (VK_S, all),
        (VK_SNAPSHOT, ctrl),
        (VK_SNAPSHOT, shift),
        (VK_SNAPSHOT, win_alt),
        (b'R'.into(), WIN_SHIFT),
        (b'A'.into(), NONE),
        // Modifiers themselves always pass.
        (0x5B, WIN),
        (0xA0, WIN_SHIFT),
    ] {
        assert_eq!(first(vk, held), Verdict::Pass, "{vk:#x} {held:?}");
    }
}

#[test]
fn a_held_key_acts_once_and_its_release_is_taken_once() {
    let mut keys = KeyFilter::default();
    assert_eq!(
        keys.feed(VK_S, true, 0, WIN_SHIFT, &[]),
        took(CaptureKey::Bar, true)
    );
    for t in [500, 530, 560, 2000, 2030] {
        assert_eq!(
            keys.feed(VK_S, true, t, WIN_SHIFT, &[]),
            KEPT,
            "repeat at {t}"
        );
    }
    // The modifiers may be released first; the S release is still ours.
    assert_eq!(keys.feed(VK_S, false, 2100, NONE, &[]), KEPT);
    assert_eq!(keys.feed(VK_S, false, 2200, NONE, &[]), Verdict::Pass);
}

#[test]
fn a_release_without_a_taken_press_passes() {
    let mut keys = KeyFilter::default();
    assert_eq!(keys.feed(VK_SNAPSHOT, false, 0, NONE, &[]), Verdict::Pass);
}

#[test]
fn a_missed_release_does_not_swallow_later_typing() {
    let mut keys = KeyFilter::default();
    keys.feed(VK_S, true, 0, WIN_SHIFT, &[]);
    // The release happened where the hook could not see it; the next S is ordinary typing.
    assert_eq!(keys.feed(VK_S, true, 5000, NONE, &[]), Verdict::Pass);
    assert_eq!(keys.feed(VK_S, false, 5050, NONE, &[]), Verdict::Pass);
    // And the next capture combination works again, also across the clock wrapping.
    keys.feed(VK_S, true, u32::MAX - 100, WIN_SHIFT, &[]);
    assert_eq!(keys.feed(VK_S, true, 200, WIN_SHIFT, &[]), KEPT);
    assert_eq!(
        keys.feed(VK_S, true, 9000, WIN_SHIFT, &[]),
        took(CaptureKey::Bar, true)
    );
}

#[test]
fn a_shortcut_the_user_gave_snapr_wins_over_the_replacement() {
    let own = [Chord {
        vk: VK_SNAPSHOT,
        held: NONE,
    }];
    let mut keys = KeyFilter::default();
    assert_eq!(
        keys.feed(VK_SNAPSHOT, true, 0, NONE, &own),
        took(CaptureKey::Own(0), false)
    );
    assert_eq!(keys.feed(VK_SNAPSHOT, false, 50, NONE, &own), KEPT);
    // The other capture keys are still replaced.
    assert_eq!(
        keys.feed(VK_SNAPSHOT, true, 100, ALT, &own),
        took(CaptureKey::ActiveWindow, true)
    );
}

#[test]
fn an_own_shortcut_that_is_not_a_capture_key_is_left_to_windows_hotkeys() {
    let held = Modifiers { ctrl: true, ..ALT };
    let own = [Chord { vk: VK_S, held }];
    let mut keys = KeyFilter::default();
    assert_eq!(keys.feed(VK_S, true, 0, held, &own), Verdict::Pass);
}
