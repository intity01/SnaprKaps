//! What the user reads for each setting, so messages never show a key from the file.

/// `(field, English, Thai)`.
const LABELS: [(&str, &str, &str); 48] = [
    (
        "replace_windows_keys",
        "Print Screen opens SnaprKaps",
        "ใช้แทนตัวจับภาพของ Windows",
    ),
    ("hotkey", "Open the capture bar", "จับภาพ (แถบเลือกโหมด)"),
    ("hotkey_fullscreen", "Capture fullscreen", "จับเต็มหน้าจอทันที"),
    ("hotkey_repeat", "Repeat last region", "จับซ้ำพื้นที่ล่าสุด"),
    (
        "hotkey_last_editor",
        "Reopen last capture",
        "เปิดภาพล่าสุดใน Editor",
    ),
    (
        "hotkey_record",
        "Record screen (MP4 / GIF)",
        "บันทึกหน้าจอ (MP4 / GIF)",
    ),
    ("bar_keys.region", "Region mode", "โหมดลากเลือก"),
    ("bar_keys.window", "Window mode", "โหมดหน้าต่าง"),
    ("bar_keys.fullscreen", "Fullscreen mode", "โหมดเต็มจอ"),
    ("bar_keys.app_1", "App button 1", "ปุ่มแอปที่ 1"),
    ("bar_keys.app_2", "App button 2", "ปุ่มแอปที่ 2"),
    ("bar_keys.app_3", "App button 3", "ปุ่มแอปที่ 3"),
    ("bar_keys.app_4", "App button 4", "ปุ่มแอปที่ 4"),
    ("bar_keys.app_5", "App button 5", "ปุ่มแอปที่ 5"),
    ("bar_keys.app_6", "App button 6", "ปุ่มแอปที่ 6"),
    ("bar_keys.screen_1", "Screen 1", "จอ 1"),
    ("bar_keys.screen_2", "Screen 2", "จอ 2"),
    ("bar_keys.screen_3", "Screen 3", "จอ 3"),
    ("bar_keys.screen_4", "Screen 4", "จอ 4"),
    ("bar_keys.all_screens", "All screens", "ทุกจอ"),
    ("bar_keys.cancel", "Cancel capture", "ยกเลิกการจับภาพ"),
    ("bar_keys.hide", "Hide / show the bar", "ซ่อน / แสดงแถบ"),
    ("editor_keys.select", "Select", "เลือก"),
    ("editor_keys.arrow", "Arrow", "ลูกศร"),
    ("editor_keys.rect", "Rectangle", "สี่เหลี่ยม"),
    ("editor_keys.pen", "Pen", "ปากกา"),
    ("editor_keys.highlighter", "Highlighter", "ไฮไลต์"),
    ("editor_keys.text", "Text", "ข้อความ"),
    ("editor_keys.step", "Step number", "ลำดับเลข"),
    ("editor_keys.blur", "Blur", "เบลอ"),
    ("editor_keys.pixelate", "Pixelate", "พิกเซล"),
    ("editor_keys.crop", "Crop", "ครอบตัด"),
    ("editor_keys.undo", "Undo", "เลิกทำ"),
    ("editor_keys.redo", "Redo", "ทำซ้ำ"),
    ("editor_keys.copy", "Copy", "คัดลอก"),
    ("editor_keys.save", "Save", "บันทึก"),
    ("editor_keys.zoom_fit", "Zoom to fit", "พอดีหน้าต่าง"),
    ("editor_keys.zoom_actual", "Zoom 100%", "ซูม 100%"),
    ("editor_keys.delete", "Delete selection", "ลบที่เลือก"),
    ("editor_keys.deselect", "Deselect", "ยกเลิกการเลือก"),
    ("palette", "Editor colours", "จานสี"),
    ("width", "Editor line width", "ความหนาเส้นเริ่มต้น"),
    ("autosave_folder", "Screenshots folder", "โฟลเดอร์บันทึกอัตโนมัติ"),
    ("frame.padding", "Frame padding", "ระยะขอบของกรอบ"),
    (
        "frame.corner_radius",
        "Frame corner radius",
        "ความโค้งมุมของกรอบ",
    ),
    ("frame.shadow", "Frame shadow", "ความเข้มเงาของกรอบ"),
    ("frame.wallpaper_blur", "Background blur", "ความเบลอพื้นหลัง"),
    ("pinned_apps", "Pinned apps", "แอปที่ปักหมุด"),
];

/// The setting's name on screen; a field without one keeps its file key.
pub fn field_label(field: &str, thai: bool) -> &str {
    LABELS
        .iter()
        .find(|(f, _, _)| *f == field)
        .map_or(field, |&(_, en, th)| if thai { th } else { en })
}

/// The name with the part of the app it belongs to, for messages that cross sections.
pub fn qualified_label(field: &str, thai: bool) -> String {
    let section = match field.split_once('.') {
        Some(("bar_keys", _)) if thai => "แถบจับภาพ: ",
        Some(("bar_keys", _)) => "Capture bar: ",
        Some(("editor_keys", _)) => "Editor: ",
        _ => "",
    };
    format!("{section}{}", field_label(field, thai))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::SCHEMA_KEYS;

    #[test]
    fn every_shortcut_has_a_name_in_both_languages() {
        let shortcuts = SCHEMA_KEYS.iter().filter(|k| {
            k.starts_with("hotkey") || k.starts_with("bar_keys.") || k.starts_with("editor_keys.")
        });
        for key in shortcuts {
            assert_ne!(field_label(key, false), *key);
            assert!(
                field_label(key, true) != *key && field_label(key, true) != field_label(key, false),
                "{key} has no Thai name"
            );
        }
    }
}
