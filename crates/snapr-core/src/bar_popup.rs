//! Popup rows (screens, overflow apps, an app's windows) and where the popup goes.

use super::items::{all_screens_name, monogram, screen_name, screen_number, truncate};
use crate::apps_list::AppGroup;
use crate::bar::{BarAction, BarIcon, BarInput, PopupItem, PopupKind};
use crate::geometry::Rect;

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
    overflow_apps: &[AppGroup],
) -> (Option<Rect>, Vec<PopupItem>) {
    let m = &input.monitor;
    let entries: Vec<PopupItem> = match kind {
        PopupKind::Monitors => (0..input.monitor_count)
            .map(|idx| {
                row(
                    BarIcon::Screen(screen_number(idx)),
                    screen_name(input.thai, idx),
                    BarAction::CaptureMonitor(idx),
                )
            })
            .chain(std::iter::once(row(
                BarIcon::AllScreens,
                all_screens_name(input.thai).into(),
                BarAction::CaptureAllMonitors,
            )))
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
    let wanted = if input.style.bottom {
        anchor.top - m.px(6.0) - pop_h
    } else {
        anchor.bottom + m.px(6.0)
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
                top + pad + i as i32 * row_h,
                pop_w - pad * 2,
                row_h,
            );
            p
        })
        .collect();
    (Some(pop_rect), placed)
}
