//! Slot mapping & row tables for Shortcut Manager (global, capture-bar, and editor scopes).

use snaprkaps_settings::{Hotkey, KeyScope, Settings};

pub use crate::prefs_slot_rows::{BAR_ROWS, EDITOR_ROWS, GLOBAL_ROWS};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeySlot {
    Hotkey,
    HotkeyFullscreen,
    HotkeyRepeat,
    HotkeyLastEditor,
    HotkeyRecord,
    BarRegion,
    BarWindow,
    BarFullscreen,
    BarApp1,
    BarApp2,
    BarApp3,
    BarApp4,
    BarApp5,
    BarApp6,
    BarScreen1,
    BarScreen2,
    BarScreen3,
    BarScreen4,
    BarAllScreens,
    BarShape,
    BarRatio,
    BarCancel,
    BarHide,
    EdSelect,
    EdArrow,
    EdRect,
    EdPen,
    EdHighlighter,
    EdText,
    EdStep,
    EdBlur,
    EdPixelate,
    EdCrop,
    EdUndo,
    EdRedo,
    EdCopy,
    EdSave,
    EdZoomFit,
    EdZoomActual,
    EdDelete,
    EdDeselect,
}

impl KeySlot {
    pub fn field(self) -> &'static str {
        match self {
            Self::Hotkey => "hotkey",
            Self::HotkeyFullscreen => "hotkey_fullscreen",
            Self::HotkeyRepeat => "hotkey_repeat",
            Self::HotkeyLastEditor => "hotkey_last_editor",
            Self::HotkeyRecord => "hotkey_record",
            Self::BarRegion => "bar_keys.region",
            Self::BarWindow => "bar_keys.window",
            Self::BarFullscreen => "bar_keys.fullscreen",
            Self::BarApp1 => "bar_keys.app_1",
            Self::BarApp2 => "bar_keys.app_2",
            Self::BarApp3 => "bar_keys.app_3",
            Self::BarApp4 => "bar_keys.app_4",
            Self::BarApp5 => "bar_keys.app_5",
            Self::BarApp6 => "bar_keys.app_6",
            Self::BarScreen1 => "bar_keys.screen_1",
            Self::BarScreen2 => "bar_keys.screen_2",
            Self::BarScreen3 => "bar_keys.screen_3",
            Self::BarScreen4 => "bar_keys.screen_4",
            Self::BarAllScreens => "bar_keys.all_screens",
            Self::BarShape => "bar_keys.shape",
            Self::BarRatio => "bar_keys.ratio",
            Self::BarCancel => "bar_keys.cancel",
            Self::BarHide => "bar_keys.hide",
            Self::EdSelect => "editor_keys.select",
            Self::EdArrow => "editor_keys.arrow",
            Self::EdRect => "editor_keys.rect",
            Self::EdPen => "editor_keys.pen",
            Self::EdHighlighter => "editor_keys.highlighter",
            Self::EdText => "editor_keys.text",
            Self::EdStep => "editor_keys.step",
            Self::EdBlur => "editor_keys.blur",
            Self::EdPixelate => "editor_keys.pixelate",
            Self::EdCrop => "editor_keys.crop",
            Self::EdUndo => "editor_keys.undo",
            Self::EdRedo => "editor_keys.redo",
            Self::EdCopy => "editor_keys.copy",
            Self::EdSave => "editor_keys.save",
            Self::EdZoomFit => "editor_keys.zoom_fit",
            Self::EdZoomActual => "editor_keys.zoom_actual",
            Self::EdDelete => "editor_keys.delete",
            Self::EdDeselect => "editor_keys.deselect",
        }
    }

    pub fn scope(self) -> KeyScope {
        match self {
            Self::Hotkey
            | Self::HotkeyFullscreen
            | Self::HotkeyRepeat
            | Self::HotkeyLastEditor
            | Self::HotkeyRecord => KeyScope::Global,
            Self::BarRegion
            | Self::BarWindow
            | Self::BarFullscreen
            | Self::BarApp1
            | Self::BarApp2
            | Self::BarApp3
            | Self::BarApp4
            | Self::BarApp5
            | Self::BarApp6
            | Self::BarScreen1
            | Self::BarScreen2
            | Self::BarScreen3
            | Self::BarScreen4
            | Self::BarAllScreens
            | Self::BarShape
            | Self::BarRatio
            | Self::BarCancel
            | Self::BarHide => KeyScope::CaptureBar,
            _ => KeyScope::Editor,
        }
    }

    pub fn is_optional(self) -> bool {
        matches!(
            self,
            Self::HotkeyFullscreen
                | Self::HotkeyRepeat
                | Self::HotkeyLastEditor
                | Self::HotkeyRecord
                | Self::BarScreen1
                | Self::BarScreen2
                | Self::BarScreen3
                | Self::BarScreen4
                | Self::BarAllScreens
                | Self::BarShape
                | Self::BarRatio
        )
    }
}

pub fn get_slot(s: &Settings, slot: KeySlot) -> Option<Hotkey> {
    match slot {
        KeySlot::Hotkey => Some(s.hotkey),
        KeySlot::HotkeyFullscreen => s.hotkey_fullscreen,
        KeySlot::HotkeyRepeat => s.hotkey_repeat,
        KeySlot::HotkeyLastEditor => s.hotkey_last_editor,
        KeySlot::HotkeyRecord => s.hotkey_record,
        KeySlot::BarRegion => Some(s.bar_keys.region),
        KeySlot::BarWindow => Some(s.bar_keys.window),
        KeySlot::BarFullscreen => Some(s.bar_keys.fullscreen),
        KeySlot::BarApp1 => Some(s.bar_keys.apps[0]),
        KeySlot::BarApp2 => Some(s.bar_keys.apps[1]),
        KeySlot::BarApp3 => Some(s.bar_keys.apps[2]),
        KeySlot::BarApp4 => Some(s.bar_keys.apps[3]),
        KeySlot::BarApp5 => Some(s.bar_keys.apps[4]),
        KeySlot::BarApp6 => Some(s.bar_keys.apps[5]),
        KeySlot::BarScreen1 => s.bar_keys.screens[0],
        KeySlot::BarScreen2 => s.bar_keys.screens[1],
        KeySlot::BarScreen3 => s.bar_keys.screens[2],
        KeySlot::BarScreen4 => s.bar_keys.screens[3],
        KeySlot::BarAllScreens => s.bar_keys.all_screens,
        KeySlot::BarShape => s.bar_keys.shape,
        KeySlot::BarRatio => s.bar_keys.ratio,
        KeySlot::BarCancel => Some(s.bar_keys.cancel),
        KeySlot::BarHide => Some(s.bar_keys.hide),
        KeySlot::EdSelect => Some(s.editor_keys.select),
        KeySlot::EdArrow => Some(s.editor_keys.arrow),
        KeySlot::EdRect => Some(s.editor_keys.rect),
        KeySlot::EdPen => Some(s.editor_keys.pen),
        KeySlot::EdHighlighter => Some(s.editor_keys.highlighter),
        KeySlot::EdText => Some(s.editor_keys.text),
        KeySlot::EdStep => Some(s.editor_keys.step),
        KeySlot::EdBlur => Some(s.editor_keys.blur),
        KeySlot::EdPixelate => Some(s.editor_keys.pixelate),
        KeySlot::EdCrop => Some(s.editor_keys.crop),
        KeySlot::EdUndo => Some(s.editor_keys.undo),
        KeySlot::EdRedo => Some(s.editor_keys.redo),
        KeySlot::EdCopy => Some(s.editor_keys.copy),
        KeySlot::EdSave => Some(s.editor_keys.save),
        KeySlot::EdZoomFit => Some(s.editor_keys.zoom_fit),
        KeySlot::EdZoomActual => Some(s.editor_keys.zoom_actual),
        KeySlot::EdDelete => Some(s.editor_keys.delete),
        KeySlot::EdDeselect => Some(s.editor_keys.deselect),
    }
}

pub fn set_slot(s: &mut Settings, slot: KeySlot, hk: Hotkey) {
    match slot {
        KeySlot::Hotkey => s.hotkey = hk,
        KeySlot::HotkeyFullscreen => s.hotkey_fullscreen = Some(hk),
        KeySlot::HotkeyRepeat => s.hotkey_repeat = Some(hk),
        KeySlot::HotkeyLastEditor => s.hotkey_last_editor = Some(hk),
        KeySlot::HotkeyRecord => s.hotkey_record = Some(hk),
        KeySlot::BarRegion => s.bar_keys.region = hk,
        KeySlot::BarWindow => s.bar_keys.window = hk,
        KeySlot::BarFullscreen => s.bar_keys.fullscreen = hk,
        KeySlot::BarApp1 => s.bar_keys.apps[0] = hk,
        KeySlot::BarApp2 => s.bar_keys.apps[1] = hk,
        KeySlot::BarApp3 => s.bar_keys.apps[2] = hk,
        KeySlot::BarApp4 => s.bar_keys.apps[3] = hk,
        KeySlot::BarApp5 => s.bar_keys.apps[4] = hk,
        KeySlot::BarApp6 => s.bar_keys.apps[5] = hk,
        KeySlot::BarScreen1 => s.bar_keys.screens[0] = Some(hk),
        KeySlot::BarScreen2 => s.bar_keys.screens[1] = Some(hk),
        KeySlot::BarScreen3 => s.bar_keys.screens[2] = Some(hk),
        KeySlot::BarScreen4 => s.bar_keys.screens[3] = Some(hk),
        KeySlot::BarAllScreens => s.bar_keys.all_screens = Some(hk),
        KeySlot::BarShape => s.bar_keys.shape = Some(hk),
        KeySlot::BarRatio => s.bar_keys.ratio = Some(hk),
        KeySlot::BarCancel => s.bar_keys.cancel = hk,
        KeySlot::BarHide => s.bar_keys.hide = hk,
        KeySlot::EdSelect => s.editor_keys.select = hk,
        KeySlot::EdArrow => s.editor_keys.arrow = hk,
        KeySlot::EdRect => s.editor_keys.rect = hk,
        KeySlot::EdPen => s.editor_keys.pen = hk,
        KeySlot::EdHighlighter => s.editor_keys.highlighter = hk,
        KeySlot::EdText => s.editor_keys.text = hk,
        KeySlot::EdStep => s.editor_keys.step = hk,
        KeySlot::EdBlur => s.editor_keys.blur = hk,
        KeySlot::EdPixelate => s.editor_keys.pixelate = hk,
        KeySlot::EdCrop => s.editor_keys.crop = hk,
        KeySlot::EdUndo => s.editor_keys.undo = hk,
        KeySlot::EdRedo => s.editor_keys.redo = hk,
        KeySlot::EdCopy => s.editor_keys.copy = hk,
        KeySlot::EdSave => s.editor_keys.save = hk,
        KeySlot::EdZoomFit => s.editor_keys.zoom_fit = hk,
        KeySlot::EdZoomActual => s.editor_keys.zoom_actual = hk,
        KeySlot::EdDelete => s.editor_keys.delete = hk,
        KeySlot::EdDeselect => s.editor_keys.deselect = hk,
    }
}

pub fn clear_slot(s: &mut Settings, slot: KeySlot) {
    match slot {
        KeySlot::HotkeyFullscreen => s.hotkey_fullscreen = None,
        KeySlot::HotkeyRepeat => s.hotkey_repeat = None,
        KeySlot::HotkeyLastEditor => s.hotkey_last_editor = None,
        KeySlot::HotkeyRecord => s.hotkey_record = None,
        KeySlot::BarScreen1 => s.bar_keys.screens[0] = None,
        KeySlot::BarScreen2 => s.bar_keys.screens[1] = None,
        KeySlot::BarScreen3 => s.bar_keys.screens[2] = None,
        KeySlot::BarScreen4 => s.bar_keys.screens[3] = None,
        KeySlot::BarAllScreens => s.bar_keys.all_screens = None,
        KeySlot::BarShape => s.bar_keys.shape = None,
        KeySlot::BarRatio => s.bar_keys.ratio = None,
        _ => {}
    }
}

/// The key a slot starts with; the screen buttons start with none.
pub fn default_slot(slot: KeySlot) -> Option<Hotkey> {
    get_slot(&Settings::default(), slot)
}
