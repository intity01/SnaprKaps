//! Headless unit tests for `bar` layout, hit-testing, overflow, DPI scaling, and extensibility.

use super::*;
use crate::apps_list::AppWindow;

pub(super) fn mon(w: i32, h: i32, dpi: u32) -> Monitor {
    Monitor {
        rect: Rect::from_size(0, 0, w, h),
        dpi,
        primary: true,
    }
}

pub(super) fn app_group(exe: &str, name: &str, count: usize, start_hwnd: isize) -> AppGroup {
    let windows = (0..count)
        .map(|i| AppWindow {
            hwnd: start_hwnd + i as isize,
            exe_name: exe.into(),
            display_name: name.into(),
            title: format!("{name} Window {}", i + 1),
            z_order: i,
        })
        .collect();
    AppGroup {
        exe_name: exe.into(),
        display_name: name.into(),
        windows,
    }
}

#[test]
fn single_monitor_hides_screen_buttons_multi_monitor_shows_them() {
    let layout1 = build_bar(
        &BarInput {
            monitor: mon(1920, 1080, 96),
            monitor_count: 1,
            mode: CaptureMode::Region,
            apps: &[],
            thai: false,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &[],
        },
        None,
    );
    assert!(!layout1.items.iter().any(|(i, _)| matches!(
        i.action,
        BarAction::CaptureMonitor(_) | BarAction::CaptureAllMonitors
    )));

    let layout2 = build_bar(
        &BarInput {
            monitor: mon(1920, 1080, 96),
            monitor_count: 2,
            mode: CaptureMode::Window,
            apps: &[],
            thai: true,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &[],
        },
        None,
    );
    let labels: Vec<&str> = layout2
        .items
        .iter()
        .map(|(i, _)| i.label.as_str())
        .collect();
    assert!(labels.contains(&"จับจอ 1"));
    assert!(labels.contains(&"จับจอ 2"));
    assert!(labels.contains(&"จับทุกจอ"));
}

#[test]
fn spills_beyond_six_apps_or_narrow_150pct_monitor_into_overflow_popup() {
    let apps: Vec<AppGroup> = (0..8)
        .map(|i| {
            app_group(
                &format!("app{i}.exe"),
                &format!("AppNumber{i}"),
                1,
                100 + i as isize,
            )
        })
        .collect();

    let narrow = build_bar(
        &BarInput {
            monitor: mon(1280, 720, 144), // 150% DPI
            monitor_count: 2,
            mode: CaptureMode::Region,
            apps: &apps,
            thai: false,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &[],
        },
        None,
    );
    assert!(
        narrow.bar_rect.right <= 1280 && narrow.bar_rect.left >= 0,
        "bar must stay inside 1280px @ 150% monitor: {:?}",
        narrow.bar_rect
    );
    assert!(!narrow.overflow_apps.is_empty());
    let overflow_btn = narrow
        .items
        .iter()
        .find(|(it, _)| it.action == BarAction::OpenOverflow)
        .expect("overflow button present");
    let center = Point::new(
        (overflow_btn.1.left + overflow_btn.1.right) / 2,
        (overflow_btn.1.top + overflow_btn.1.bottom) / 2,
    );
    assert_eq!(hit_test(&narrow, center), Some(BarAction::OpenOverflow));

    let with_pop = build_bar(
        &BarInput {
            monitor: mon(1280, 720, 144),
            monitor_count: 2,
            mode: CaptureMode::Region,
            apps: &apps,
            thai: false,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &[],
        },
        Some((&PopupKind::Overflow, overflow_btn.1)),
    );
    let pr = with_pop.popup_rect.expect("popup rect");
    assert!(pr.right <= 1280 && pr.bottom <= 720);
    assert_eq!(with_pop.popup_items.len(), with_pop.overflow_apps.len());
}

#[test]
fn app_windows_popup_picks_exact_hwnd_and_extra_item_hit_tests() {
    let apps = vec![app_group("brave.exe", "Brave", 3, 500)];
    let custom = [BarItem {
        id: 777,
        icon: BarIcon::More,
        label: "Timer".into(),
        key: String::new(),
        monogram: None,
        exe_name: None,
        window_count: 0,
        active: false,
        separator_before: true,
        action: BarAction::Custom(42),
    }];
    let initial = build_bar(
        &BarInput {
            monitor: mon(1920, 1080, 96),
            monitor_count: 1,
            mode: CaptureMode::Region,
            apps: &apps,
            thai: false,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &custom,
        },
        None,
    );
    let (_, brave_rect) = initial
        .items
        .iter()
        .find(|(it, _)| it.exe_name.as_deref() == Some("brave.exe"))
        .expect("brave pill");
    let (_, custom_rect) = initial
        .items
        .iter()
        .find(|(it, _)| it.action == BarAction::Custom(42))
        .expect("custom item");
    assert_eq!(
        hit_test(
            &initial,
            Point::new(
                (custom_rect.left + custom_rect.right) / 2,
                custom_rect.top + 5
            )
        ),
        Some(BarAction::Custom(42))
    );

    let pop = build_bar(
        &BarInput {
            monitor: mon(1920, 1080, 96),
            monitor_count: 1,
            mode: CaptureMode::Region,
            apps: &apps,
            thai: false,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &custom,
        },
        Some((
            &PopupKind::AppWindows {
                exe_name: "brave.exe".into(),
            },
            *brave_rect,
        )),
    );
    assert_eq!(pop.popup_items.len(), 3);
    let second = &pop.popup_items[1];
    assert_eq!(
        hit_test(
            &pop,
            Point::new(
                (second.rect.left + second.rect.right) / 2,
                second.rect.top + 5
            )
        ),
        Some(BarAction::CaptureApp {
            exe_name: "brave.exe".into(),
            hwnd: 501,
        })
    );
}

#[test]
fn ocr_extra_item_places_on_bar_and_hit_tests() {
    let extra = [
        BarItem {
            id: 800,
            icon: BarIcon::Record,
            label: "Record".into(),
            key: String::new(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: false,
            separator_before: true,
            action: BarAction::Custom(800),
        },
        BarItem {
            id: 801,
            icon: BarIcon::Ocr,
            label: "Copy text (OCR)".into(),
            key: String::new(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: true,
            separator_before: false,
            action: BarAction::Custom(801),
        },
    ];
    let layout = build_bar(
        &BarInput {
            monitor: mon(1920, 1080, 96),
            monitor_count: 1,
            mode: CaptureMode::Region,
            apps: &[],
            thai: false,
            style: BarStyle::default(),
            keys: &BarKeyText::default(),
            extra_items: &extra,
        },
        None,
    );
    let (item, rect) = layout
        .items
        .iter()
        .find(|(it, _)| it.icon == BarIcon::Ocr)
        .expect("OCR bar item");
    assert!(item.active);
    assert_eq!(
        hit_test(
            &layout,
            Point::new((rect.left + rect.right) / 2, (rect.top + rect.bottom) / 2)
        ),
        Some(BarAction::Custom(801))
    );
}
