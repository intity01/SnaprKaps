//! Pure physical-pixel layout and hit-testing for the capture Mode Bar (`#![forbid(unsafe_code)]`).

#[path = "bar_items.rs"]
mod items;
#[path = "bar_label.rs"]
mod label;
#[path = "bar_place.rs"]
mod place;
#[path = "bar_popup.rs"]
mod popup;

pub use label::place_label;

use items::{app_item, overflow_item, static_items, trailing_items};
use place::{place_bar, total_width};
use popup::place_popup;

use crate::apps_list::AppGroup;
use crate::cut::{Cut, Ratio};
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
    OpenMonitors,
    OpenOverflow,
    Close,
    Custom(u32),
}

/// The symbol drawn on a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarIcon {
    Region,
    Window,
    Fullscreen,
    /// One monitor, with its 1-based number inside.
    Screen(u8),
    AllScreens,
    ScreenMenu,
    More,
    Close,
    Record,
    Ocr,
    /// The outline the next drag is cut to.
    Shape(Cut),
    /// The ratio the next drag is held to.
    Ratio(Ratio),
    /// The app's own icon (its first letter until the icon has loaded).
    App,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarItem {
    pub id: u32,
    pub icon: BarIcon,
    /// Tooltip text: the name.
    pub label: String,
    /// The shortcut that does the same; empty when there is none.
    pub key: String,
    pub monogram: Option<char>,
    pub exe_name: Option<String>,
    pub window_count: usize,
    pub active: bool,
    pub separator_before: bool,
    pub action: BarAction,
}

/// How the bar is laid out; mirrors the `[bar]` settings, plus where the user put the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarStyle {
    pub max_apps: usize,
    pub bottom: bool,
    pub merge_monitors: bool,
    pub hint: bool,
    /// Top left corner after the bar was moved by its grip; `None` keeps the place above.
    pub at: Option<Point>,
}

impl Default for BarStyle {
    fn default() -> Self {
        Self {
            max_apps: MAX_BAR_APPS,
            bottom: false,
            merge_monitors: false,
            hint: true,
            at: None,
        }
    }
}

/// Shortcut texts shown in tooltips and the hint; an empty text is not shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BarKeyText {
    pub region: String,
    pub window: String,
    pub fullscreen: String,
    pub apps: [String; MAX_BAR_APPS],
    /// Screens 1 to 4, then every screen.
    pub screens: [String; 4],
    pub all_screens: String,
    pub cancel: String,
    pub hide: String,
}

pub struct BarInput<'a> {
    pub monitor: Monitor,
    pub monitor_count: usize,
    pub mode: CaptureMode,
    pub apps: &'a [AppGroup],
    pub thai: bool,
    pub style: BarStyle,
    pub keys: &'a BarKeyText,
    pub extra_items: &'a [BarItem],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupItem {
    pub rect: Rect,
    pub icon: BarIcon,
    pub label: String,
    /// A note at the right end: a shortcut or a window title.
    pub sublabel: Option<String>,
    pub monogram: Option<char>,
    pub exe_name: Option<String>,
    pub action: BarAction,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PopupKind {
    Monitors,
    Overflow,
    AppWindows { exe_name: String },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BarLayout {
    /// The monitor the bar is on, and its scaling.
    pub screen: Rect,
    pub dpi: u32,
    /// Labels and popups open upwards.
    pub bottom: bool,
    pub bar_rect: Rect,
    /// The bear: hold it to move the bar.
    pub grip_rect: Rect,
    pub items: Vec<(BarItem, Rect)>,
    pub overflow_apps: Vec<AppGroup>,
    pub popup_rect: Option<Rect>,
    pub popup_items: Vec<PopupItem>,
    pub hint: Option<String>,
    /// Room reserved for the hint; the drawn pill is centred in it and fits the text.
    pub hint_rect: Option<Rect>,
}

impl BarLayout {
    /// The groove that holds the three capture modes.
    pub fn track(&self) -> Option<Rect> {
        let mut modes = self
            .items
            .iter()
            .filter(|(it, _)| place::is_choice(it))
            .map(|(_, r)| *r);
        let first = modes.next()?;
        let last = modes.next_back().unwrap_or(first);
        Some(Rect::new(first.left, first.top, last.right, last.bottom))
    }

    /// Logical pixels to physical pixels on the bar's monitor.
    pub fn px(&self, logical: f32) -> i32 {
        Monitor {
            rect: self.screen,
            dpi: self.dpi.max(96),
            primary: false,
        }
        .px(logical)
    }
}

pub fn build_bar(input: &BarInput<'_>, open_popup: Option<(&PopupKind, Rect)>) -> BarLayout {
    let m = &input.monitor;
    let mut base_items = static_items(input, open_popup);
    let mut overflow_apps = Vec::new();
    let app_limit = input.apps.len().min(input.style.max_apps.min(MAX_BAR_APPS));
    let mut app_items: Vec<BarItem> = input.apps[..app_limit]
        .iter()
        .enumerate()
        .filter_map(|(i, g)| app_item(input, i, g))
        .collect();
    overflow_apps.extend(input.apps[app_limit..].iter().cloned());

    let trailing = trailing_items(input);
    let max_bar_w = (m.rect.width() - m.px(24.0)).max(m.px(120.0));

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
        let only_overflow = input.apps.len() == overflow_apps.len();
        let open = matches!(open_popup, Some((PopupKind::Overflow, _)));
        base_items.push(overflow_item(
            input,
            overflow_apps.len(),
            only_overflow,
            open,
        ));
    }
    base_items.extend(trailing);

    let (bar_rect, grip_rect, placed) = place_bar(m, &input.style, &base_items);
    let upwards = match input.style.at {
        Some(_) => bar_rect.top + bar_rect.bottom > m.rect.top + m.rect.bottom,
        None => input.style.bottom,
    };
    let (popup_rect, popup_items) = match open_popup {
        Some((kind, anchor)) => place_popup(input, kind, anchor, upwards, &overflow_apps),
        None => (None, Vec::new()),
    };

    let mut layout = BarLayout {
        screen: m.rect,
        dpi: m.dpi,
        bottom: upwards,
        bar_rect,
        grip_rect,
        items: placed,
        overflow_apps,
        popup_rect,
        popup_items,
        hint: None,
        hint_rect: None,
    };
    if input.style.hint {
        let room = bar_rect.width().max(m.px(560.0));
        layout.hint = Some(label::hint_text(input));
        layout.hint_rect = Some(place_label(&layout, bar_rect, room, m.px(28.0)));
    }
    layout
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

/// Whether `p` is on the bar or its popup. The hint is not clickable, so it does not count.
pub fn contains(layout: &BarLayout, p: Point) -> bool {
    layout.bar_rect.contains(p) || layout.popup_rect.is_some_and(|r| r.contains(p))
}

#[cfg(test)]
#[path = "bar_style_tests.rs"]
mod style_tests;
#[cfg(test)]
#[path = "bar_tests.rs"]
mod tests;
