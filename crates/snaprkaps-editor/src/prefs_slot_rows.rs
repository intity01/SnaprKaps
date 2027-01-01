//! Ordered row lists for the Shortcut Manager scopes.

use crate::prefs_slots::KeySlot;

pub const GLOBAL_ROWS: &[KeySlot] = &[
    KeySlot::Hotkey,
    KeySlot::HotkeyFullscreen,
    KeySlot::HotkeyRepeat,
    KeySlot::HotkeyLastEditor,
    KeySlot::HotkeyRecord,
];

pub const BAR_ROWS: &[KeySlot] = &[
    KeySlot::BarRegion,
    KeySlot::BarWindow,
    KeySlot::BarFullscreen,
    KeySlot::BarApp1,
    KeySlot::BarApp2,
    KeySlot::BarApp3,
    KeySlot::BarApp4,
    KeySlot::BarApp5,
    KeySlot::BarApp6,
    KeySlot::BarScreen1,
    KeySlot::BarScreen2,
    KeySlot::BarScreen3,
    KeySlot::BarScreen4,
    KeySlot::BarAllScreens,
    KeySlot::BarShape,
    KeySlot::BarRatio,
    KeySlot::BarCancel,
    KeySlot::BarHide,
];

pub const EDITOR_ROWS: &[KeySlot] = &[
    KeySlot::EdSelect,
    KeySlot::EdArrow,
    KeySlot::EdRect,
    KeySlot::EdPen,
    KeySlot::EdHighlighter,
    KeySlot::EdText,
    KeySlot::EdStep,
    KeySlot::EdBlur,
    KeySlot::EdPixelate,
    KeySlot::EdCrop,
    KeySlot::EdUndo,
    KeySlot::EdRedo,
    KeySlot::EdCopy,
    KeySlot::EdSave,
    KeySlot::EdZoomFit,
    KeySlot::EdZoomActual,
    KeySlot::EdDelete,
    KeySlot::EdDeselect,
];
