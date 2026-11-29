//! Pure physical-pixel layout and hit-testing for the capture Mode Bar (`#![forbid(unsafe_code)]`).

#[path = "bar_items.rs"]
mod items;

use items::{app_item, place_popup, static_items, trailing_items};

use crate::apps_list::AppGroup;
use crate::geometry::{Point, Rect};
use crate::monitor::Monitor;
use crate::selection::CaptureMode;

pub const MAX_BAR_APPS: usize = 6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BarAction {
    SetMode(CaptureMode),
    CaptureMonitor(usize),
    CaptureAllMonitors,
    CaptureApp { exe_name: String, hwnd: isize },
    OpenOverflow,
    Close,
    Custom(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarItem {
    pub id: u32,
    pub label: String,
    pub monogram: Option<char>,
    pub exe_name: Option<String>,
    pub window_count: usize,
    pub active: bool,
    pub separator_before: bool,
    pub action: BarAction,
}

pub struct BarInput<'a> {
    pub monitor: Monitor,
    pub monitor_count: usize,
    pub mode: CaptureMode,
    pub apps: &'a [AppGroup],
    pub thai: bool,
    pub extra_items: &'a [BarItem],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupItem {
    pub rect: Rect,
    pub label: String,
    pub sublabel: Option<String>,
    pub monogram: Option<char>,
    pub exe_name: Option<String>,
    pub action: BarAction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PopupKind {
    Overflow,
    AppWindows { exe_name: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BarLayout {
    pub bar_rect: Rect,
    pub items: Vec<(BarItem, Rect)>,
    pub overflow_apps: Vec<AppGroup>,
    pub popup_rect: Option<Rect>,
    pub popup_items: Vec<PopupItem>,
}

pub fn build_bar(input: &BarInput<'_>, open_popup: Option<(&PopupKind, Rect)>) -> BarLayout {
    let m = &input.monitor;
    let mut base_items = static_items(input);
    let mut overflow_apps = Vec::new();
    let app_limit = input.apps.len().min(MAX_BAR_APPS);
    let mut app_items: Vec<BarItem> = input.apps[..app_limit]
        .iter()
        .enumerate()
        .filter_map(|(i, g)| app_item(i as u32 + 100, g, i == 0))
        .collect();
    overflow_apps.extend(input.apps[app_limit..].iter().cloned());

    let trailing = trailing_items(input);
    let max_bar_w = (m.rect.width() - m.px(24.0)).max(m.px(260.0));

    while total_width(m, &base_items, &app_items, &overflow_apps, &trailing) > max_bar_w {
        if let Some(removed) = app_items.pop() {
            if let BarAction::CaptureApp { exe_name, .. } = &removed.action {
                if let Some(grp) = input.apps.iter().find(|g| g.exe_name == *exe_name) {
                    overflow_apps.insert(0, grp.clone());
                }
            }
        } else {
            break;
        }
    }

    base_items.extend(app_items);
    if !overflow_apps.is_empty() {
        base_items.push(BarItem {
            id: 199,
            label: "⋯".into(),
            monogram: None,
            exe_name: None,
            window_count: overflow_apps.len(),
            active: matches!(open_popup, Some((PopupKind::Overflow, _))),
            separator_before: input.apps.len() == overflow_apps.len(),
            action: BarAction::OpenOverflow,
        });
    }
    base_items.extend(trailing);

    let (bar_rect, placed) = place_bar(m, &base_items);
    let (popup_rect, popup_items) = match open_popup {
        Some((kind, anchor)) => place_popup(input, kind, anchor, &overflow_apps),
        None => (None, Vec::new()),
    };

    BarLayout {
        bar_rect,
        items: placed,
        overflow_apps,
        popup_rect,
        popup_items,
    }
}

pub fn hit_test(layout: &BarLayout, p: Point) -> Option<BarAction> {
    if let Some(pi) = layout.popup_items.iter().find(|it| it.rect.contains(p)) {
        return Some(pi.action.clone());
    }
    layout
        .items
        .iter()
        .find(|(_, r)| r.contains(p))
        .map(|(it, _)| it.action.clone())
}

pub fn hit_item(layout: &BarLayout, p: Point) -> Option<(&BarItem, Rect)> {
    layout
        .items
        .iter()
        .find(|(_, r)| r.contains(p))
        .map(|(it, r)| (it, *r))
}

pub fn contains(layout: &BarLayout, p: Point) -> bool {
    layout.bar_rect.contains(p) || layout.popup_rect.is_some_and(|r| r.contains(p))
}

fn item_width(m: &Monitor, it: &BarItem) -> i32 {
    if it.label == "✕" || it.label == "⋯" {
        return m.px(32.0);
    }
    let char_w = if !it.label.is_ascii() { 8.5 } else { 7.5 };
    let text_w = it.label.chars().count() as f32 * m.px(char_w) as f32;
    let icon_w = if it.monogram.is_some() { m.px(22.0) } else { 0 };
    (text_w.ceil() as i32 + m.px(16.0) + icon_w).max(m.px(44.0))
}

fn total_width(
    m: &Monitor,
    base: &[BarItem],
    apps: &[BarItem],
    overflow: &[AppGroup],
    trailing: &[BarItem],
) -> i32 {
    let gap = m.px(4.0);
    let pad = m.px(12.0);
    let mut w = pad * 2;
    for (count, it) in base
        .iter()
        .chain(apps.iter())
        .chain(trailing.iter())
        .enumerate()
    {
        if count > 0 {
            w += gap + if it.separator_before { m.px(7.0) } else { 0 };
        }
        w += item_width(m, it);
    }
    if !overflow.is_empty() {
        w += gap + m.px(32.0);
    }
    w
}

fn place_bar(m: &Monitor, items: &[BarItem]) -> (Rect, Vec<(BarItem, Rect)>) {
    let pad_x = m.px(6.0);
    let pad_y = m.px(6.0);
    let gap = m.px(4.0);
    let sep_gap = m.px(7.0);
    let item_h = m.px(28.0);
    let widths: Vec<i32> = items.iter().map(|it| item_width(m, it)).collect();
    let total_inner: i32 = widths.iter().sum::<i32>()
        + items
            .iter()
            .skip(1)
            .map(|it| gap + if it.separator_before { sep_gap } else { 0 })
            .sum::<i32>();
    let bar_w = total_inner + pad_x * 2;
    let bar_h = item_h + pad_y * 2;
    let left = (m.rect.left + (m.rect.width() - bar_w) / 2)
        .clamp(m.rect.left, (m.rect.right - bar_w).max(m.rect.left));
    let top = m.rect.top + m.px(12.0);
    let bar_rect = Rect::from_size(left, top, bar_w, bar_h);

    let mut x = left + pad_x;
    let mut placed = Vec::with_capacity(items.len());
    for (i, (it, w)) in items.iter().cloned().zip(widths).enumerate() {
        if i > 0 {
            x += gap + if it.separator_before { sep_gap } else { 0 };
        }
        let r = Rect::from_size(x, top + pad_y, w, item_h);
        x += w;
        placed.push((it, r));
    }
    (bar_rect, placed)
}

#[cfg(test)]
#[path = "bar_tests.rs"]
mod tests;
