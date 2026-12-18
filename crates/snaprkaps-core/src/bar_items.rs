//! Item builders and popup placement for `bar.rs`.

use crate::apps_list::AppGroup;
use crate::bar::{BarAction, BarIcon, BarInput, BarItem, PopupKind};
use crate::geometry::Rect;
use crate::selection::CaptureMode;

fn button(id: u32, icon: BarIcon, label: String, action: BarAction) -> BarItem {
    BarItem {
        id,
        icon,
        label,
        key: String::new(),
        monogram: None,
        exe_name: None,
        window_count: 0,
        active: false,
        separator_before: false,
        action,
    }
}

pub(crate) fn screen_name(thai: bool, idx: usize) -> String {
    if thai {
        format!("จับจอ {}", idx + 1)
    } else {
        format!("Capture screen {}", idx + 1)
    }
}

pub(crate) fn all_screens_name(thai: bool) -> &'static str {
    if thai {
        "จับทุกจอ"
    } else {
        "Capture all screens"
    }
}

/// The shortcut for a screen; the screens past the fourth have none.
pub(crate) fn screen_key(input: &BarInput<'_>, idx: usize) -> String {
    input.keys.screens.get(idx).cloned().unwrap_or_default()
}

pub(crate) fn screen_number(idx: usize) -> u8 {
    u8::try_from(idx + 1).unwrap_or(u8::MAX)
}

pub(crate) fn static_items(
    input: &BarInput<'_>,
    open_popup: Option<(&PopupKind, Rect)>,
) -> Vec<BarItem> {
    let thai = input.thai;
    let keys = input.keys;
    let mut out: Vec<BarItem> = [
        (
            1,
            BarIcon::Region,
            CaptureMode::Region,
            ("พื้นที่", "Region"),
            &keys.region,
        ),
        (
            2,
            BarIcon::Window,
            CaptureMode::Window,
            ("หน้าต่าง", "Window"),
            &keys.window,
        ),
        (
            3,
            BarIcon::Fullscreen,
            CaptureMode::Fullscreen,
            ("เต็มจอ", "Full screen"),
            &keys.fullscreen,
        ),
    ]
    .into_iter()
    .map(|(id, icon, mode, (th, en), key)| {
        let name = if thai { th } else { en }.to_string();
        BarItem {
            key: key.clone(),
            active: input.mode == mode,
            ..button(id, icon, name, BarAction::SetMode(mode))
        }
    })
    .collect();
    if input.monitor_count > 1 && input.style.merge_monitors {
        let name = if thai {
            "จับจอ…"
        } else {
            "Capture a screen…"
        };
        out.push(BarItem {
            separator_before: true,
            active: matches!(open_popup, Some((PopupKind::Monitors, _))),
            ..button(
                98,
                BarIcon::ScreenMenu,
                name.into(),
                BarAction::OpenMonitors,
            )
        });
    } else if input.monitor_count > 1 {
        for idx in 0..input.monitor_count {
            out.push(BarItem {
                separator_before: idx == 0,
                key: screen_key(input, idx),
                ..button(
                    10 + idx as u32,
                    BarIcon::Screen(screen_number(idx)),
                    screen_name(thai, idx),
                    BarAction::CaptureMonitor(idx),
                )
            });
        }
        out.push(BarItem {
            key: keys.all_screens.clone(),
            ..button(
                99,
                BarIcon::AllScreens,
                all_screens_name(thai).into(),
                BarAction::CaptureAllMonitors,
            )
        });
    }
    out
}

pub(crate) fn trailing_items(input: &BarInput<'_>) -> Vec<BarItem> {
    let mut out: Vec<BarItem> = input.extra_items.to_vec();
    let name = if input.thai {
        "ยกเลิก"
    } else {
        "Cancel"
    };
    out.push(BarItem {
        separator_before: true,
        key: input.keys.cancel.clone(),
        ..button(900, BarIcon::Close, name.into(), BarAction::Close)
    });
    out
}

/// The button for the app at `slot`, counted from the left; `slot` decides its shortcut.
pub(crate) fn app_item(input: &BarInput<'_>, slot: usize, g: &AppGroup) -> Option<BarItem> {
    let top = g.windows.first()?;
    let mut name = truncate(&g.display_name, 28);
    if g.windows.len() > 1 {
        let n = g.windows.len();
        if input.thai {
            name.push_str(&format!(" · {n} หน้าต่าง"));
        } else {
            name.push_str(&format!(" · {n} windows"));
        }
    }
    Some(BarItem {
        key: input.keys.apps.get(slot).cloned().unwrap_or_default(),
        monogram: monogram(&g.display_name),
        exe_name: Some(g.exe_name.clone()),
        window_count: g.windows.len(),
        separator_before: slot == 0,
        ..button(
            100 + slot as u32,
            BarIcon::App,
            name,
            BarAction::CaptureApp {
                exe_name: g.exe_name.clone(),
                hwnd: top.hwnd,
            },
        )
    })
}

pub(crate) fn overflow_item(
    input: &BarInput<'_>,
    count: usize,
    separator: bool,
    open: bool,
) -> BarItem {
    let name = if input.thai {
        format!("แอปอื่นอีก {count}")
    } else {
        format!("{count} more apps")
    };
    BarItem {
        window_count: count,
        active: open,
        separator_before: separator,
        ..button(199, BarIcon::More, name, BarAction::OpenOverflow)
    }
}

pub(crate) fn monogram(name: &str) -> Option<char> {
    name.chars().next().map(|c| c.to_ascii_uppercase())
}

pub(crate) fn truncate(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i >= max_chars {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}
