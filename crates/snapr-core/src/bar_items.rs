//! Item builders and popup placement for `bar.rs`.

use crate::apps_list::AppGroup;
use crate::bar::{BarAction, BarInput, BarItem, PopupItem, PopupKind};
use crate::geometry::Rect;
use crate::selection::CaptureMode;

pub(crate) fn static_items(input: &BarInput<'_>) -> Vec<BarItem> {
    let thai = input.thai;
    let mut out = vec![
        BarItem {
            id: 1,
            label: if thai {
                "พื้นที่"
            } else {
                "Region"
            }
            .into(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: input.mode == CaptureMode::Region,
            separator_before: false,
            action: BarAction::SetMode(CaptureMode::Region),
        },
        BarItem {
            id: 2,
            label: if thai {
                "หน้าต่าง"
            } else {
                "Window"
            }
            .into(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: input.mode == CaptureMode::Window,
            separator_before: false,
            action: BarAction::SetMode(CaptureMode::Window),
        },
        BarItem {
            id: 3,
            label: if thai {
                "เต็มจอ"
            } else {
                "Full screen"
            }
            .into(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: input.mode == CaptureMode::Fullscreen,
            separator_before: false,
            action: BarAction::SetMode(CaptureMode::Fullscreen),
        },
    ];
    if input.monitor_count > 1 {
        for idx in 0..input.monitor_count {
            out.push(BarItem {
                id: 10 + idx as u32,
                label: if thai {
                    format!("จอ {}", idx + 1)
                } else {
                    format!("Screen {}", idx + 1)
                },
                monogram: None,
                exe_name: None,
                window_count: 0,
                active: false,
                separator_before: idx == 0,
                action: BarAction::CaptureMonitor(idx),
            });
        }
        out.push(BarItem {
            id: 99,
            label: if thai { "ทุกจอ" } else { "All" }.into(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: false,
            separator_before: false,
            action: BarAction::CaptureAllMonitors,
        });
    }
    out
}

pub(crate) fn trailing_items(input: &BarInput<'_>) -> Vec<BarItem> {
    let mut out: Vec<BarItem> = input.extra_items.to_vec();
    out.push(BarItem {
        id: 900,
        label: "✕".into(),
        monogram: None,
        exe_name: None,
        window_count: 0,
        active: false,
        separator_before: true,
        action: BarAction::Close,
    });
    out
}

pub(crate) fn app_item(id: u32, g: &AppGroup, sep: bool) -> Option<BarItem> {
    let top = g.windows.first()?;
    let short = truncate(&g.display_name, 13);
    let label = if g.windows.len() > 1 {
        format!("{short} ·{}", g.windows.len())
    } else {
        short
    };
    let monogram = g
        .display_name
        .chars()
        .next()
        .map(|c| c.to_ascii_uppercase());
    Some(BarItem {
        id,
        label,
        monogram,
        exe_name: Some(g.exe_name.clone()),
        window_count: g.windows.len(),
        active: false,
        separator_before: sep,
        action: BarAction::CaptureApp {
            exe_name: g.exe_name.clone(),
            hwnd: top.hwnd,
        },
    })
}

pub(crate) fn place_popup(
    input: &BarInput<'_>,
    kind: &PopupKind,
    anchor: Rect,
    overflow_apps: &[AppGroup],
) -> (Option<Rect>, Vec<PopupItem>) {
    let m = &input.monitor;
    let entries: Vec<PopupItem> = match kind {
        PopupKind::Overflow => overflow_apps
            .iter()
            .filter_map(|g| {
                let top = g.windows.first()?;
                Some(PopupItem {
                    rect: Rect::default(),
                    label: g.display_name.clone(),
                    sublabel: Some(truncate(&top.title, 34)),
                    monogram: g
                        .display_name
                        .chars()
                        .next()
                        .map(|c| c.to_ascii_uppercase()),
                    exe_name: Some(g.exe_name.clone()),
                    action: BarAction::CaptureApp {
                        exe_name: g.exe_name.clone(),
                        hwnd: top.hwnd,
                    },
                })
            })
            .collect(),
        PopupKind::AppWindows { exe_name } => input
            .apps
            .iter()
            .find(|g| g.exe_name == *exe_name)
            .map(|g| {
                g.windows
                    .iter()
                    .map(|w| PopupItem {
                        rect: Rect::default(),
                        label: truncate(&w.title, 36),
                        sublabel: None,
                        monogram: g
                            .display_name
                            .chars()
                            .next()
                            .map(|c| c.to_ascii_uppercase()),
                        exe_name: Some(g.exe_name.clone()),
                        action: BarAction::CaptureApp {
                            exe_name: g.exe_name.clone(),
                            hwnd: w.hwnd,
                        },
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };
    if entries.is_empty() {
        return (None, Vec::new());
    }
    let pop_w = m
        .px(260.0)
        .min((m.rect.width() - m.px(16.0)).max(m.px(160.0)));
    let row_h = m.px(32.0);
    let pad = m.px(6.0);
    let pop_h = entries.len() as i32 * row_h + pad * 2;
    let left = anchor.left.clamp(
        m.rect.left + m.px(4.0),
        (m.rect.right - pop_w - m.px(4.0)).max(m.rect.left),
    );
    let top = (anchor.bottom + m.px(6.0)).min((m.rect.bottom - pop_h - m.px(4.0)).max(m.rect.top));
    let pop_rect = Rect::from_size(left, top, pop_w, pop_h);
    let placed = entries
        .into_iter()
        .enumerate()
        .map(|(i, mut p)| {
            p.rect = Rect::from_size(
                left + pad,
                top + pad + i as i32 * row_h,
                pop_w - pad * 2,
                row_h,
            );
            p
        })
        .collect();
    (Some(pop_rect), placed)
}

fn truncate(s: &str, max_chars: usize) -> String {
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
