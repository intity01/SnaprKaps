//! Headless tests for the icon bar: tooltips, style options, hint and label placement.

use super::tests::{app_group, mon};
use super::*;

fn keys() -> BarKeyText {
    BarKeyText {
        region: "1".into(),
        window: "2".into(),
        fullscreen: "3".into(),
        apps: ["4", "5", "6", "7", "8", "9"].map(String::from),
        cancel: "Esc".into(),
        hide: "Tab".into(),
        ..Default::default()
    }
}

fn build(
    monitor_count: usize,
    apps: &[AppGroup],
    style: BarStyle,
    popup: Option<(&PopupKind, Rect)>,
) -> BarLayout {
    build_bar(
        &BarInput {
            monitor: mon(1920, 1080, 96),
            monitor_count,
            mode: CaptureMode::Region,
            apps,
            thai: false,
            style,
            keys: &keys(),
            extra_items: &[],
        },
        popup,
    )
}

fn many_apps(n: usize) -> Vec<AppGroup> {
    (0..n)
        .map(|i| {
            app_group(
                &format!("a{i}.exe"),
                &format!("App{i}"),
                1 + i % 2,
                10 * i as isize,
            )
        })
        .collect()
}

#[test]
fn buttons_are_square_icons_whose_tooltips_name_the_shortcut() {
    let l = build(2, &many_apps(2), BarStyle::default(), None);
    assert!(
        l.items
            .iter()
            .all(|(it, r)| r.height() == 40
                && r.width() == if place::is_choice(it) { 46 } else { 40 })
    );
    let tips: Vec<(BarIcon, &str, &str)> = l
        .items
        .iter()
        .map(|(i, _)| (i.icon, i.label.as_str(), i.key.as_str()))
        .collect();
    assert_eq!(
        tips,
        vec![
            (BarIcon::Region, "Region", "1"),
            (BarIcon::Window, "Window", "2"),
            (BarIcon::Fullscreen, "Full screen", "3"),
            (BarIcon::Screen(1), "Capture screen 1", ""),
            (BarIcon::Screen(2), "Capture screen 2", ""),
            (BarIcon::AllScreens, "Capture all screens", ""),
            (BarIcon::App, "App0", "4"),
            (BarIcon::App, "App1 · 2 windows", "5"),
            (BarIcon::Close, "Cancel", "Esc"),
        ]
    );
}

#[test]
fn four_app_style_moves_the_rest_into_overflow() {
    let style = BarStyle {
        max_apps: 4,
        ..Default::default()
    };
    let l = build(1, &many_apps(6), style, None);
    let apps = l
        .items
        .iter()
        .filter(|(i, _)| i.icon == BarIcon::App)
        .count();
    assert_eq!((apps, l.overflow_apps.len()), (4, 2));
    assert!(l.items.iter().any(|(i, _)| i.label == "2 more apps"));
}

#[test]
fn merged_screens_become_one_button_that_lists_every_screen() {
    let style = BarStyle {
        merge_monitors: true,
        ..Default::default()
    };
    let closed = build(2, &[], style, None);
    let (_, anchor) = closed
        .items
        .iter()
        .find(|(i, _)| i.action == BarAction::OpenMonitors)
        .expect("screen menu button");
    assert!(!closed
        .items
        .iter()
        .any(|(i, _)| matches!(i.icon, BarIcon::Screen(_))));
    let open = build(2, &[], style, Some((&PopupKind::Monitors, *anchor)));
    let actions: Vec<BarAction> = open.popup_items.iter().map(|p| p.action.clone()).collect();
    assert_eq!(
        actions,
        vec![
            BarAction::CaptureMonitor(0),
            BarAction::CaptureMonitor(1),
            BarAction::CaptureAllMonitors
        ]
    );
    let single = build(1, &[], style, None);
    assert!(!single
        .items
        .iter()
        .any(|(i, _)| i.action == BarAction::OpenMonitors));
}

#[test]
fn bottom_bar_opens_popup_hint_and_labels_upwards() {
    let style = BarStyle {
        bottom: true,
        merge_monitors: true,
        ..Default::default()
    };
    let closed = build(2, &[], style, None);
    assert_eq!(closed.bar_rect.bottom, 1080 - 12);
    let anchor = closed.items[3].1;
    let open = build(2, &[], style, Some((&PopupKind::Monitors, anchor)));
    assert!(open.popup_rect.expect("popup").bottom <= anchor.top);
    assert!(closed.hint_rect.expect("hint").bottom <= closed.bar_rect.top);
    let tip = place_label(&closed, closed.items[0].1, 120, 24);
    assert!(tip.bottom <= closed.bar_rect.top);
}

#[test]
fn hint_follows_the_mode_and_can_be_turned_off() {
    let on = build(1, &[], BarStyle::default(), None);
    let text = on.hint.as_deref().expect("hint");
    assert!(
        text.contains("Drag") && text.ends_with("Esc cancel · Tab hide bar"),
        "{text}"
    );
    assert!(on.hint_rect.expect("room").top >= on.bar_rect.bottom);
    let off = build(
        1,
        &[],
        BarStyle {
            hint: false,
            ..Default::default()
        },
        None,
    );
    assert_eq!((off.hint, off.hint_rect), (None, None));
}

#[test]
fn labels_never_leave_the_monitor() {
    let l = build(1, &[], BarStyle::default(), None);
    for anchor_x in [0, 1900] {
        let r = place_label(&l, Rect::from_size(anchor_x, 16, 32, 32), 300, 24);
        assert!(r.left >= 0 && r.right <= 1920, "{r:?}");
        assert!(r.top >= l.bar_rect.bottom);
    }
    assert!(place_label(&l, l.bar_rect, 5000, 24).width() <= 1920);
}

#[test]
fn capture_bar_items_start_with_the_bear_and_share_one_track() {
    let l = build(2, &many_apps(3), BarStyle::default(), None);
    assert_eq!(l.grip_rect.width(), 38);
    assert_eq!(l.grip_rect.left - l.bar_rect.left, 8);
    assert_eq!(l.bar_rect.height(), 56);
    let track = l.track().expect("three modes");
    assert_eq!(track.width(), 3 * 46);
    assert_eq!(track.left - l.grip_rect.right, 4);
    // Between groups: a gap, the line with 6 px on each side, a gap.
    assert_eq!(l.items[3].1.left - track.right, 21);
    assert_eq!(l.items[4].1.left - l.items[3].1.right, 4);
    let last = l.items.last().expect("close");
    assert_eq!(l.bar_rect.right - last.1.right, 8);
}

#[test]
fn capture_bar_items_follow_a_moved_bar_that_stays_on_its_screen() {
    let at = |x, y| BarStyle {
        at: Some(Point::new(x, y)),
        merge_monitors: true,
        ..Default::default()
    };
    let low = build(2, &[], at(300, 900), None);
    assert_eq!(low.bar_rect.top_left(), Point::new(300, 900));
    assert!(low.bottom, "near the bottom, labels and lists open upwards");
    assert!(low.hint_rect.expect("hint").bottom <= low.bar_rect.top);
    let high = build(2, &[], at(300, 100), None);
    assert!(!high.bottom);
    let open = build(
        2,
        &[],
        at(300, 900),
        Some((&PopupKind::Monitors, low.items[3].1)),
    );
    assert!(open.popup_rect.expect("list").bottom <= low.bar_rect.top - 12);
    let off = build(2, &[], at(-500, 5000), None);
    assert_eq!((off.bar_rect.left, off.bar_rect.bottom), (8, 1080 - 8));
}
