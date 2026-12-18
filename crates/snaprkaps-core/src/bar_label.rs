//! Text for the Mode Bar's tooltips and hint, and where those labels go.

use crate::bar::{BarIcon, BarInput, BarLayout};
use crate::geometry::Rect;
use crate::glass::TIP_GAP;
use crate::selection::CaptureMode;

/// The one-line hint that tells a new user what to do in the current mode.
pub(crate) fn hint_text(input: &BarInput<'_>) -> String {
    let thai = input.thai;
    let on = |icon| input.extra_items.iter().any(|i| i.active && i.icon == icon);
    let task = if on(BarIcon::Record) {
        Some(("to record", "ที่จะอัด"))
    } else if on(BarIcon::Ocr) {
        Some(("to copy its text", "ที่จะคัดลอกข้อความ"))
    } else {
        None
    };
    let action = match (task, input.mode, thai) {
        (Some((en, _)), CaptureMode::Region, false) => format!("Drag over the area {en}"),
        (Some((_, th)), CaptureMode::Region, true) => format!("ลากครอบพื้นที่{th}"),
        (Some((en, _)), CaptureMode::Window, false) => format!("Click the window {en}"),
        (Some((_, th)), CaptureMode::Window, true) => format!("คลิกหน้าต่าง{th}"),
        (Some((en, _)), CaptureMode::Fullscreen, false) => format!("Click the screen {en}"),
        (Some((_, th)), CaptureMode::Fullscreen, true) => format!("คลิกจอ{th}"),
        (None, mode, thai) => plain_action(mode, thai).to_string(),
    };
    let mut out = action;
    for (key, th, en) in [
        (&input.keys.cancel, "ยกเลิก", "cancel"),
        (&input.keys.hide, "ซ่อนแถบ", "hide bar"),
    ] {
        if !key.is_empty() {
            out.push_str(&format!(" · {key} {}", if thai { th } else { en }));
        }
    }
    out
}

/// The hint before anything is turned on.
fn plain_action(mode: CaptureMode, thai: bool) -> &'static str {
    match (mode, thai) {
        (CaptureMode::Region, true) => "ลากเพื่อเลือกพื้นที่ หรือคลิกหน้าต่าง",
        (CaptureMode::Region, false) => "Drag to select an area, or click a window",
        (CaptureMode::Window, true) => "คลิกหน้าต่างที่ต้องการ",
        (CaptureMode::Window, false) => "Click the window you want",
        (CaptureMode::Fullscreen, true) => "คลิกจอที่ต้องการ",
        (CaptureMode::Fullscreen, false) => "Click the screen you want",
    }
}

/// Places a `width` × `height` label centred on `anchor`, just outside the bar (below a top bar,
/// above a bottom bar), without leaving the monitor.
pub fn place_label(layout: &BarLayout, anchor: Rect, width: i32, height: i32) -> Rect {
    let screen = layout.screen;
    let margin = layout.px(4.0);
    let gap = layout.px(TIP_GAP);
    let width = width.min((screen.width() - margin * 2).max(1));
    let centred = anchor.left + (anchor.width() - width) / 2;
    let left = centred.clamp(
        screen.left + margin,
        (screen.right - width - margin).max(screen.left + margin),
    );
    let top = if layout.bottom {
        layout.bar_rect.top - gap - height
    } else {
        layout.bar_rect.bottom + gap
    };
    Rect::from_size(left, top, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar::{BarAction, BarItem, BarKeyText, BarStyle};
    use crate::monitor::Monitor;

    fn hint(mode: CaptureMode, on: Option<BarIcon>) -> String {
        let item = |icon| BarItem {
            id: 800,
            icon,
            label: String::new(),
            key: String::new(),
            monogram: None,
            exe_name: None,
            window_count: 0,
            active: on == Some(icon),
            separator_before: false,
            action: BarAction::Custom(800),
        };
        let extra = [item(BarIcon::Record), item(BarIcon::Ocr)];
        let keys = BarKeyText::default();
        hint_text(&BarInput {
            monitor: Monitor {
                rect: Rect::from_size(0, 0, 1920, 1080),
                dpi: 96,
                primary: true,
            },
            monitor_count: 1,
            mode,
            apps: &[],
            thai: false,
            style: BarStyle::default(),
            keys: &keys,
            extra_items: &extra,
        })
    }

    #[test]
    fn hint_says_what_comes_next_once_record_or_copy_text_is_on() {
        let plain = hint(CaptureMode::Region, None);
        assert!(plain.starts_with("Drag to select an area"), "{plain}");
        for mode in [
            CaptureMode::Region,
            CaptureMode::Window,
            CaptureMode::Fullscreen,
        ] {
            let rec = hint(mode, Some(BarIcon::Record));
            assert!(rec.contains("to record"), "{mode:?}: {rec}");
            let ocr = hint(mode, Some(BarIcon::Ocr));
            assert!(ocr.contains("text"), "{mode:?}: {ocr}");
        }
    }
}
