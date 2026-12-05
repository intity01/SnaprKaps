//! What the bar shows: its layout from the settings, and the view handed to the overlay.

use snaprkaps_core::apps_list::AppGroup;
use snaprkaps_core::bar::{
    self, BarAction, BarIcon, BarInput, BarItem, BarKeyText, BarLayout, BarStyle, PopupKind,
};
use snaprkaps_core::{CaptureMode, Monitor, Point, Rect};
use snaprkaps_overlay::BarView;
use snaprkaps_settings::Settings;

use super::Session;

pub const RECORD_BTN_ID: u32 = 800;

pub fn build_layout(
    monitor: Monitor,
    monitor_count: usize,
    mode: CaptureMode,
    groups: &[AppGroup],
    popup: Option<&(PopupKind, Rect)>,
    settings: &Settings,
    record_mode: bool,
) -> BarLayout {
    let popup_ref = popup.map(|(k, r)| (k, *r));
    let k = &settings.bar_keys;
    let keys = BarKeyText {
        region: k.region.label(),
        window: k.window.label(),
        fullscreen: k.fullscreen.label(),
        apps: k.apps.map(|key| key.label()),
        screens: k
            .screens
            .map(|key| key.map_or_else(String::new, |k| k.label())),
        all_screens: k.all_screens.map_or_else(String::new, |k| k.label()),
        cancel: k.cancel.label(),
        hide: k.hide.label(),
    };
    let rec_key = settings
        .hotkey_record
        .map_or_else(String::new, |hk| hk.label());
    let rec_name = if crate::host::thai_ui() {
        "บันทึกวิดีโอ / GIF"
    } else {
        "Record MP4 / GIF"
    };
    let rec_label = if rec_key.is_empty() {
        rec_name.to_string()
    } else {
        format!("{rec_name} ({rec_key})")
    };
    let extra = [BarItem {
        id: RECORD_BTN_ID,
        icon: BarIcon::Record,
        label: rec_label,
        monogram: None,
        exe_name: None,
        window_count: 0,
        active: record_mode,
        separator_before: true,
        action: BarAction::Custom(RECORD_BTN_ID),
    }];
    bar::build_bar(
        &BarInput {
            monitor,
            monitor_count,
            mode,
            apps: groups,
            thai: crate::host::thai_ui(),
            style: BarStyle {
                max_apps: usize::from(settings.bar.max_apps),
                bottom: settings.bar.bottom,
                merge_monitors: settings.bar.merge_monitors,
                hint: settings.bar.hint,
            },
            keys: &keys,
            extra_items: &extra,
        },
        popup_ref,
    )
}

/// The bar to draw, or `None` while a drag is in progress or the user has hidden it.
pub(super) fn bar_view<'a>(s: &'a Session, settings: &Settings) -> Option<BarView<'a>> {
    let visible = !s.bar_hidden && !s.selection.is_dragging();
    visible.then_some(BarView {
        layout: &s.bar_layout,
        dpi: s.bar_monitor.dpi,
        hover: s.bar_hover,
        dim_idle: settings.bar.dim_idle,
        animate: s.bar_animate,
    })
}

/// Whether `p` is on a bar the user can see.
pub(super) fn on_bar(s: &Session, p: Point) -> bool {
    !s.bar_hidden && bar::contains(&s.bar_layout, p)
}
