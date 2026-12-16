//! Popup rows (screens, overflow apps, an app's windows) and where the popup goes.

use super::items::{all_screens_name, monogram, screen_key, screen_name, screen_number, truncate};
use crate::apps_list::AppGroup;
use crate::bar::{BarAction, BarIcon, BarInput, PopupItem, PopupKind};
use crate::geometry::Rect;
use crate::glass::{MENU_GAP, MENU_ROW, MENU_W, PAD};

/// Lists of apps and windows are wider than the mock-up's menu, so titles can be told apart.
const LIST_W: f32 = 320.0;
const ROW_GAP: f32 = 2.0;

fn row(icon: BarIcon, label: String, action: BarAction) -> PopupItem {
    PopupItem {
        rect: Rect::default(),
        icon,
        label,
        sublabel: None,
        monogram: None,
        exe_name: None,
        action,
    }
}

fn app_row(g: &AppGroup, label: String, sublabel: Option<String>, hwnd: isize) -> PopupItem {
    PopupItem {
        sublabel,
        monogram: monogram(&g.display_name),
        exe_name: Some(g.exe_name.clone()),
        ..row(
            BarIcon::App,
            label,
            BarAction::CaptureApp {
                exe_name: g.exe_name.clone(),
                hwnd,
            },
        )
    }
}

pub(crate) fn place_popup(
    input: &BarInput<'_>,
    kind: &PopupKind,
    anchor: Rect,
    upwards: bool,
    overflow_apps: &[AppGroup],
) -> (Option<Rect>, Vec<PopupItem>) {
    let m = &input.monitor;
    let note = |key: String| Some(key).filter(|k| !k.is_empty());
    let entries: Vec<PopupItem> = match kind {
        PopupKind::Monitors => (0..input.monitor_count)
            .map(|idx| PopupItem {
                sublabel: note(screen_key(input, idx)),
                ..row(
                    BarIcon::Screen(screen_number(idx)),
                    screen_name(input.thai, idx),
                    BarAction::CaptureMonitor(idx),
                )
            })
            .chain(std::iter::once(PopupItem {
                sublabel: note(input.keys.all_screens.clone()),
                ..row(
                    BarIcon::AllScreens,
                    all_screens_name(input.thai).into(),
                    BarAction::CaptureAllMonitors,
                )
            }))
            .collect(),
        PopupKind::Overflow => overflow_apps
            .iter()
            .filter_map(|g| {
                let top = g.windows.first()?;
                Some(app_row(
                    g,
                    g.display_name.clone(),
                    Some(truncate(&top.title, 34)),
                    top.hwnd,
                ))
            })
            .collect(),
        PopupKind::AppWindows { exe_name } => input
            .apps
            .iter()
            .find(|g| g.exe_name == *exe_name)
            .map(|g| {
                g.windows
                    .iter()
                    .map(|w| app_row(g, truncate(&w.title, 36), None, w.hwnd))
                    .collect()
            })
            .unwrap_or_default(),
    };
    if entries.is_empty() {
        return (None, Vec::new());
    }
    let width = if *kind == PopupKind::Monitors {
        MENU_W
    } else {
        LIST_W
    };
    let pop_w = m
        .px(width)
        .min((m.rect.width() - m.px(16.0)).max(m.px(160.0)));
    let (row_h, step) = (m.px(MENU_ROW), m.px(MENU_ROW + ROW_GAP));
    let pad = m.px(PAD);
    let pop_h = (entries.len() as i32 - 1) * step + row_h + pad * 2;
    // Centred on its button, like the labels.
    let left = (anchor.left + (anchor.width() - pop_w) / 2).clamp(
        m.rect.left + m.px(4.0),
        (m.rect.right - pop_w - m.px(4.0)).max(m.rect.left + m.px(4.0)),
    );
    // The buttons sit `PAD` inside the bar.
    let wanted = if upwards {
        anchor.top - m.px(PAD + MENU_GAP) - pop_h
    } else {
        anchor.bottom + m.px(PAD + MENU_GAP)
    };
    let top = wanted.clamp(
        m.rect.top,
        (m.rect.bottom - pop_h - m.px(4.0)).max(m.rect.top),
    );
    let pop_rect = Rect::from_size(left, top, pop_w, pop_h);
    let placed = entries
        .into_iter()
        .enumerate()
        .map(|(i, mut p)| {
            p.rect = Rect::from_size(
                left + pad,
                top + pad + i as i32 * step,
                pop_w - pad * 2,
                row_h,
            );
            p
        })
        .collect();
    (Some(pop_rect), placed)
}
