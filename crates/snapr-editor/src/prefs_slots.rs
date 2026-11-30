//! Slot mapping & row tables for Shortcut Manager (global, capture-bar, and editor scopes).

use snapr_settings::{
    Hotkey, KeyScope, Settings, DEFAULT_FULLSCREEN, DEFAULT_LAST_EDITOR, DEFAULT_REPEAT,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeySlot {
    Hotkey,
    HotkeyFullscreen,
    HotkeyRepeat,
    HotkeyLastEditor,
    BarRegion,
    BarWindow,
    BarFullscreen,
    BarApp1,
    BarApp2,
    BarApp3,
    BarApp4,
    BarApp5,
    BarApp6,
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
            Self::BarRegion => "bar_keys.region",
            Self::BarWindow => "bar_keys.window",
            Self::BarFullscreen => "bar_keys.fullscreen",
            Self::BarApp1 => "bar_keys.app_1",
            Self::BarApp2 => "bar_keys.app_2",
            Self::BarApp3 => "bar_keys.app_3",
            Self::BarApp4 => "bar_keys.app_4",
            Self::BarApp5 => "bar_keys.app_5",
            Self::BarApp6 => "bar_keys.app_6",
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
            Self::Hotkey | Self::HotkeyFullscreen | Self::HotkeyRepeat | Self::HotkeyLastEditor => {
                KeyScope::Global
            }
            Self::BarRegion
            | Self::BarWindow
            | Self::BarFullscreen
            | Self::BarApp1
            | Self::BarApp2
            | Self::BarApp3
            | Self::BarApp4
            | Self::BarApp5
            | Self::BarApp6
            | Self::BarCancel
            | Self::BarHide => KeyScope::CaptureBar,
            _ => KeyScope::Editor,
        }
    }

    pub fn is_optional(self) -> bool {
        matches!(
            self,
            Self::HotkeyFullscreen | Self::HotkeyRepeat | Self::HotkeyLastEditor
        )
    }
}

pub fn get_slot(s: &Settings, slot: KeySlot) -> Option<Hotkey> {
    match slot {
        KeySlot::Hotkey => Some(s.hotkey),
        KeySlot::HotkeyFullscreen => s.hotkey_fullscreen,
        KeySlot::HotkeyRepeat => s.hotkey_repeat,
        KeySlot::HotkeyLastEditor => s.hotkey_last_editor,
        KeySlot::BarRegion => Some(s.bar_keys.region),
        KeySlot::BarWindow => Some(s.bar_keys.window),
        KeySlot::BarFullscreen => Some(s.bar_keys.fullscreen),
        KeySlot::BarApp1 => Some(s.bar_keys.apps[0]),
        KeySlot::BarApp2 => Some(s.bar_keys.apps[1]),
        KeySlot::BarApp3 => Some(s.bar_keys.apps[2]),
        KeySlot::BarApp4 => Some(s.bar_keys.apps[3]),
        KeySlot::BarApp5 => Some(s.bar_keys.apps[4]),
        KeySlot::BarApp6 => Some(s.bar_keys.apps[5]),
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
        KeySlot::BarRegion => s.bar_keys.region = hk,
        KeySlot::BarWindow => s.bar_keys.window = hk,
        KeySlot::BarFullscreen => s.bar_keys.fullscreen = hk,
        KeySlot::BarApp1 => s.bar_keys.apps[0] = hk,
        KeySlot::BarApp2 => s.bar_keys.apps[1] = hk,
        KeySlot::BarApp3 => s.bar_keys.apps[2] = hk,
        KeySlot::BarApp4 => s.bar_keys.apps[3] = hk,
        KeySlot::BarApp5 => s.bar_keys.apps[4] = hk,
        KeySlot::BarApp6 => s.bar_keys.apps[5] = hk,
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
        _ => {}
    }
}

pub fn default_slot(slot: KeySlot) -> Hotkey {
    let d = Settings::default();
    match slot {
        KeySlot::HotkeyFullscreen => DEFAULT_FULLSCREEN,
        KeySlot::HotkeyRepeat => DEFAULT_REPEAT,
        KeySlot::HotkeyLastEditor => DEFAULT_LAST_EDITOR,
        _ => get_slot(&d, slot).unwrap_or_default(),
    }
}

pub const GLOBAL_ROWS: &[(KeySlot, &str, &str)] = &[
    (KeySlot::Hotkey, "Capture (mode bar)", "จับภาพ (แถบเลือกโหมด)"),
    (
        KeySlot::HotkeyFullscreen,
        "Capture fullscreen",
        "จับเต็มหน้าจอทันที",
    ),
    (KeySlot::HotkeyRepeat, "Repeat last region", "จับซ้ำพื้นที่ล่าสุด"),
    (
        KeySlot::HotkeyLastEditor,
        "Reopen last capture",
        "เปิดภาพล่าสุดใน Editor",
    ),
];

pub const BAR_ROWS: &[(KeySlot, &str, &str)] = &[
    (KeySlot::BarRegion, "Region mode", "โหมดลากเลือก"),
    (KeySlot::BarWindow, "Window mode", "โหมดหน้าต่าง"),
    (KeySlot::BarFullscreen, "Fullscreen mode", "โหมดเต็มจอ"),
    (KeySlot::BarApp1, "Pinned App 1", "แอปปักหมุด 1"),
    (KeySlot::BarApp2, "Pinned App 2", "แอปปักหมุด 2"),
    (KeySlot::BarApp3, "Pinned App 3", "แอปปักหมุด 3"),
    (KeySlot::BarApp4, "Pinned App 4", "แอปปักหมุด 4"),
    (KeySlot::BarApp5, "Pinned App 5", "แอปปักหมุด 5"),
    (KeySlot::BarApp6, "Pinned App 6", "แอปปักหมุด 6"),
    (KeySlot::BarCancel, "Cancel overlay", "ยกเลิกการจับภาพ"),
    (KeySlot::BarHide, "Hide / show the bar", "ซ่อน / แสดงแถบ"),
];

pub const EDITOR_ROWS: &[(KeySlot, &str, &str)] = &[
    (KeySlot::EdSelect, "Select", "เลือก"),
    (KeySlot::EdArrow, "Arrow", "ลูกศร"),
    (KeySlot::EdRect, "Rectangle", "สี่เหลี่ยม"),
    (KeySlot::EdPen, "Pen", "ปากกา"),
    (KeySlot::EdHighlighter, "Highlighter", "ไฮไลต์"),
    (KeySlot::EdText, "Text", "ข้อความ"),
    (KeySlot::EdStep, "Step counter", "ลำดับเลข"),
    (KeySlot::EdBlur, "Blur", "เบลอ"),
    (KeySlot::EdPixelate, "Pixelate", "พิกเซล"),
    (KeySlot::EdCrop, "Crop", "ครอบตัด"),
    (KeySlot::EdUndo, "Undo", "เลิกทำ"),
    (KeySlot::EdRedo, "Redo", "ทำซ้ำ"),
    (KeySlot::EdCopy, "Copy", "คัดลอก"),
    (KeySlot::EdSave, "Save", "บันทึก"),
    (KeySlot::EdZoomFit, "Zoom fit", "พอดีหน้าต่าง"),
    (KeySlot::EdZoomActual, "Zoom 100%", "ซูม 100%"),
    (KeySlot::EdDelete, "Delete selection", "ลบที่เลือก"),
    (KeySlot::EdDeselect, "Deselect", "ยกเลิกการเลือก"),
];
