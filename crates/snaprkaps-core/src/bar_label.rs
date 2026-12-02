//! Text for the Mode Bar's tooltips and hint, and where those labels go.

use crate::bar::{BarInput, BarLayout};
use crate::geometry::Rect;
use crate::selection::CaptureMode;

/// `name (key)`, or just the name when no shortcut applies.
pub(crate) fn with_key(name: &str, key: &str) -> String {
    if key.is_empty() {
        name.to_string()
    } else {
        format!("{name} ({key})")
    }
}

/// The one-line hint that tells a new user what to do in the current mode.
pub(crate) fn hint_text(input: &BarInput<'_>) -> String {
    let thai = input.thai;
    let action = match (input.mode, thai) {
        (CaptureMode::Region, true) => "ลากเพื่อเลือกพื้นที่ หรือคลิกหน้าต่าง",
        (CaptureMode::Region, false) => "Drag to select an area, or click a window",
        (CaptureMode::Window, true) => "คลิกหน้าต่างที่ต้องการ",
        (CaptureMode::Window, false) => "Click the window you want",
        (CaptureMode::Fullscreen, true) => "คลิกจอที่ต้องการ",
        (CaptureMode::Fullscreen, false) => "Click the screen you want",
    };
    let mut out = action.to_string();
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

/// Places a `width` × `height` label centred on `anchor`, just outside the bar (below a top bar,
/// above a bottom bar), without leaving the monitor.
pub fn place_label(layout: &BarLayout, anchor: Rect, width: i32, height: i32) -> Rect {
    let screen = layout.screen;
    let margin = layout.px(4.0);
    let gap = layout.px(6.0);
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
