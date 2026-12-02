use super::*;
use snaprkaps_core::bar::{BarAction, BarIcon, BarItem, PopupItem};

fn sample_item(label: &str, exe: Option<&str>, left: i32) -> (BarItem, Rect) {
    (
        BarItem {
            id: 1,
            icon: BarIcon::Region,
            label: label.into(),
            monogram: exe.map(|_| 'A'),
            exe_name: exe.map(str::to_string),
            window_count: 1,
            active: false,
            separator_before: false,
            action: BarAction::Close,
        },
        Rect::from_size(left, 18, 60, 28),
    )
}

#[test]
fn surface_rect_unions_popup_and_inflates_by_dpi() {
    let mut l = BarLayout {
        bar_rect: Rect::from_size(100, 12, 200, 40),
        ..Default::default()
    };
    assert_eq!(surface_rect(&l, 96), Rect::new(98, 10, 302, 54));
    l.popup_rect = Some(Rect::from_size(240, 58, 120, 80));
    assert_eq!(surface_rect(&l, 144), Rect::new(98, 10, 362, 140));
}

#[test]
fn hover_and_static_bar_detection_work() {
    let mut l = BarLayout {
        bar_rect: Rect::from_size(100, 12, 200, 40),
        items: vec![sample_item("Region", None, 106)],
        ..Default::default()
    };
    assert_eq!(
        hover_indices(&l, Some(Point::new(110, 20))),
        (Some(0), None)
    );
    assert_eq!(hover_indices(&l, Some(Point::new(10, 10))), (None, None));
    assert!(is_static_bar(&l, None));
    assert!(!is_static_bar(&l, Some(0)));
    // A bar with apps keeps the pre-drawn slot too: the next first frame draws it.
    l.items.push(sample_item("Chrome", Some("chrome.exe"), 170));
    assert!(is_static_bar(&l, None));
    l.popup_rect = Some(Rect::from_size(120, 58, 100, 40));
    assert!(!is_static_bar(&l, None));
}

#[test]
fn layout_matches_ignores_monitor_translation() {
    let a = BarLayout {
        bar_rect: Rect::from_size(100, 12, 200, 40),
        items: vec![sample_item("Region", None, 106)],
        popup_rect: Some(Rect::from_size(120, 58, 100, 40)),
        popup_items: vec![PopupItem {
            rect: Rect::from_size(126, 64, 88, 28),
            icon: BarIcon::App,
            label: "Win".into(),
            sublabel: None,
            monogram: None,
            exe_name: None,
            action: BarAction::Close,
        }],
        ..Default::default()
    };
    let mut b = a.clone();
    b.bar_rect = Rect::from_size(2020, 12, 200, 40);
    b.items[0].1 = Rect::from_size(2026, 18, 60, 28);
    b.popup_rect = Some(Rect::from_size(2040, 58, 100, 40));
    b.popup_items[0].rect = Rect::from_size(2046, 64, 88, 28);
    assert!(layout_matches(&a, &b));
    b.items[0].0.active = true;
    assert!(!layout_matches(&a, &b));
}

#[test]
fn surface_keeps_room_for_the_hint_above_or_below() {
    let mut l = BarLayout {
        bar_rect: Rect::from_size(100, 500, 200, 40),
        hint_rect: Some(Rect::from_size(40, 546, 320, 22)),
        ..Default::default()
    };
    assert_eq!(surface_rect(&l, 96), Rect::new(38, 498, 362, 570));
    l.hint_rect = Some(Rect::from_size(40, 472, 320, 22));
    assert_eq!(surface_rect(&l, 96), Rect::new(38, 470, 362, 542));
}
