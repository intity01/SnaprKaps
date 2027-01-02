//! What the bar shows: its layout from the settings, and the view handed to the overlay.

use snaprkaps_core::apps_list::AppGroup;
use snaprkaps_core::bar::{
    self, BarAction, BarIcon, BarInput, BarItem, BarKeyText, BarLayout, BarStyle, PopupKind,
};
use snaprkaps_core::{CaptureMode, Cut, Monitor, Point, Ratio, Rect};
use snaprkaps_overlay::BarView;
use snaprkaps_settings::Settings;

use super::Session;

pub const RECORD_BTN_ID: u32 = 800;
pub const OCR_BTN_ID: u32 = 801;

#[allow(clippy::too_many_arguments)]
pub fn build_layout(
    monitor: Monitor,
    monitor_count: usize,
    mode: CaptureMode,
    groups: &[AppGroup],
    popup: Option<&(PopupKind, Rect)>,
    settings: &Settings,
    (record_mode, ocr_mode): (bool, bool),
    shape: (Cut, Ratio),
    at: Option<Point>,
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
    let thai = crate::host::thai_ui();
    let rec_name = if thai {
        "บันทึกวิดีโอ / GIF"
    } else {
        "Record MP4 / GIF"
    };
    let ocr_label = if thai {
        "คัดลอกข้อความ (OCR)"
    } else {
        "Copy text (OCR)"
    };
    let [shape, ratio] = super::shape_flow::buttons(shape, k, thai);
    let extra = [
        shape,
        ratio,
        BarItem {
            id: RECORD_BTN_ID,
            icon: BarIcon::Record,
            label: rec_name.to_string(),
            key: rec_key,
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: record_mode,
            separator_before: false,
            action: BarAction::Custom(RECORD_BTN_ID),
        },
        BarItem {
            id: OCR_BTN_ID,
            icon: BarIcon::Ocr,
            label: ocr_label.to_string(),
            key: String::new(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: ocr_mode,
            separator_before: false,
            action: BarAction::Custom(OCR_BTN_ID),
        },
    ];
    // No app buttons means no overflow button either.
    let apps = if settings.bar.max_apps == 0 {
        &[]
    } else {
        groups
    };
    bar::build_bar(
        &BarInput {
            monitor,
            monitor_count,
            mode,
            apps,
            thai,
            style: BarStyle {
                max_apps: usize::from(settings.bar.max_apps),
                bottom: settings.bar.bottom,
                merge_monitors: settings.bar.merge_monitors,
                hint: settings.bar.hint,
                at,
            },
            keys: &keys,
            extra_items: &extra,
        },
        popup_ref,
    )
}

pub(super) fn app_buttons(layout: &BarLayout) -> usize {
    layout
        .items
        .iter()
        .filter(|(it, _)| it.exe_name.is_some())
        .count()
}

/// Where snaprkaps-bench clicks to capture an app; (0, 0) when the bar has no app button.
pub(super) fn first_app_button(layout: &BarLayout) -> (i32, i32) {
    layout
        .items
        .iter()
        .find(|(it, _)| it.exe_name.is_some())
        .map_or((0, 0), |(_, r)| {
            ((r.left + r.right) / 2, (r.top + r.bottom) / 2)
        })
}

/// The bar to draw, or `None` while a drag is in progress or the user has hidden it.
pub(super) fn bar_view<'a>(s: &'a Session, settings: &Settings) -> Option<BarView<'a>> {
    let visible = !s.bar_hidden && !s.selection.is_dragging();
    visible.then_some(BarView {
        layout: &s.bar_layout,
        hover: s.bar_hover,
        dim_idle: settings.bar.dim_idle,
        animate: s.bar_animate,
        pressed: s.bar_click,
    })
}

/// Whether `p` is on a bar the user can see.
pub(super) fn on_bar(s: &Session, p: Point) -> bool {
    !s.bar_hidden && bar::contains(&s.bar_layout, p)
}

pub(super) fn selection_view(s: &Session) -> Option<snaprkaps_overlay::SelectionView<'_>> {
    let (rect, kind) = s.selection.highlight_with_kind()?;
    let whole_screen = matches!(kind, snaprkaps_core::PickKind::Monitor);
    let (dragging, label) = match kind {
        snaprkaps_core::PickKind::Dragged => (true, None),
        snaprkaps_core::PickKind::Window(idx) => (
            false,
            s.visible_windows
                .get(idx)
                .map(|w| w.title.as_str())
                .filter(|t| !t.is_empty()),
        ),
        snaprkaps_core::PickKind::Monitor => (false, None),
    };
    Some(snaprkaps_overlay::SelectionView {
        rect,
        dragging,
        label,
        whole_screen,
        cut: if dragging {
            s.selection.cut()
        } else {
            Cut::Rect
        },
    })
}
