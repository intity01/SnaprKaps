//! The Shape and Ratio buttons of the capture bar: what the next drag is cut to and held to.
//! Every capture starts again with a plain rectangle, as it does with the mode.

use snaprkaps_core::bar::{BarAction, BarIcon, BarItem};
use snaprkaps_core::{CaptureMode, Cut, Ratio, Selection};
use snaprkaps_settings::BarShortcuts;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_SHIFT};

use super::bar_flow::rebuild_and_draw;
use super::App;

pub const SHAPE_BTN_ID: u32 = 802;
pub const RATIO_BTN_ID: u32 = 803;

/// The two buttons. They are always there, so no button moves when one is pressed.
pub(super) fn buttons((cut, ratio): (Cut, Ratio), keys: &BarShortcuts, thai: bool) -> [BarItem; 2] {
    let shape = match (cut, thai) {
        (Cut::Rect, true) => "รูปทรง: สี่เหลี่ยม",
        (Cut::Rect, false) => "Shape: rectangle",
        (Cut::Rounded, true) => "รูปทรง: มุมมน",
        (Cut::Rounded, false) => "Shape: rounded corners",
        (Cut::Ellipse, true) => "รูปทรง: วงรี",
        (Cut::Ellipse, false) => "Shape: ellipse",
        (Cut::Circle, true) => "รูปทรง: วงกลม",
        (Cut::Circle, false) => "Shape: circle",
    };
    let held = match (ratio, thai) {
        (Ratio::Free, true) => "สัดส่วน: อิสระ (กด Shift ค้าง = 1:1)",
        (Ratio::Free, false) => "Ratio: free (hold Shift for 1:1)",
        (Ratio::Square, true) => "สัดส่วน: 1:1",
        (Ratio::Square, false) => "Ratio: 1:1",
        (Ratio::Wide, true) => "สัดส่วน: 16:9",
        (Ratio::Wide, false) => "Ratio: 16:9",
    };
    let item = |id, icon, label: &str, key: Option<snaprkaps_settings::Hotkey>, active| BarItem {
        id,
        icon,
        label: label.to_string(),
        key: key.map_or_else(String::new, |k| k.label()),
        monogram: None,
        exe_name: None,
        window_count: 0,
        active,
        separator_before: id == SHAPE_BTN_ID,
        action: BarAction::Custom(id),
    };
    [
        item(
            SHAPE_BTN_ID,
            BarIcon::Shape(cut),
            shape,
            keys.shape,
            cut != Cut::Rect,
        ),
        item(
            RATIO_BTN_ID,
            BarIcon::Ratio(ratio),
            held,
            keys.ratio,
            ratio != Ratio::Free,
        ),
    ]
}

/// Goes to the next shape. A clip or copied text has no shape, so those are turned off.
pub(super) fn next_shape(app: &mut App) {
    choose(app, |selection| selection.set_cut(selection.cut().next()));
    if let Some(s) = app.session.as_mut() {
        if s.selection.cut() != Cut::Rect {
            (s.record_mode, s.ocr_mode) = (false, false);
        }
    }
    rebuild_and_draw(app);
}

pub(super) fn next_ratio(app: &mut App) {
    choose(app, |selection| {
        selection.set_ratio(selection.ratio().next())
    });
    rebuild_and_draw(app);
}

/// Shape and ratio belong to a dragged region, so choosing one goes to that mode.
fn choose(app: &mut App, change: impl FnOnce(&mut Selection)) {
    app.mode = CaptureMode::Region;
    if let Some(s) = app.session.as_mut() {
        s.selection.set_mode(CaptureMode::Region);
        s.bar_popup = None;
        change(&mut s.selection);
    }
}

pub(super) fn shift_down() -> bool {
    // SAFETY: plain key state query.
    unsafe { GetKeyState(i32::from(VK_SHIFT.0)) < 0 }
}
