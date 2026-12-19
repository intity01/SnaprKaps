//! The "replace the Windows capture keys" box, in Setup's shortcut step and on the Shortcuts tab.

use egui::RichText;

use crate::fields;
use crate::prefs_ui::fonts::semibold;
use crate::prefs_ui::rows::{self, check};
use crate::tokens;

/// What is said beside the box, so the user knows what they are agreeing to.
pub fn explanation(thai: bool) -> [&'static str; 3] {
    if thai {
        [
            "PrintScreen และ Win+Shift+S เปิดแถบจับภาพ · Alt+PrintScreen จับหน้าต่างที่ใช้อยู่ · \
             Win+PrintScreen จับทุกจอและบันทึกเป็นไฟล์ (ปุ่มที่ตั้งเป็นปุ่มลัดของ SnaprKaps เองยังทำตามที่ตั้ง)",
            "ทำงานเฉพาะตอน SnaprKaps เปิดอยู่ ปิด SnaprKaps หรือเอาติ๊กออกแล้วบันทึก ปุ่มกลับเป็นของ Windows ไม่มีการแก้ค่าของ Windows",
            "ตอนหน้าต่างที่เปิดแบบผู้ดูแลระบบ (admin) อยู่หน้า ปุ่มยังเป็นของ Windows",
        ]
    } else {
        [
            "PrintScreen and Win+Shift+S open the capture bar · Alt+PrintScreen captures the \
             window in front · Win+PrintScreen captures every screen to a file (a key set as one of \
             SnaprKaps's own shortcuts keeps doing that)",
            "Only while SnaprKaps runs: quit it, or turn this off, and the keys are Windows' again. \
             No Windows setting is changed.",
            "While a window running as administrator is in front, the keys stay Windows'.",
        ]
    }
}

/// Draws the box. With it ticked and SnaprKaps not starting with Windows, offers that; `true`
/// means the user accepted the offer.
pub fn card(ui: &mut egui::Ui, replace: &mut bool, starts_with_windows: bool, thai: bool) -> bool {
    let mut start = false;
    rows::card(ui, |ui| {
        let label = if thai {
            "ใช้แทนตัวจับภาพของ Windows"
        } else {
            "Print Screen opens SnaprKaps"
        };
        fields::drawn(ui, "replace_windows_keys");
        let label = semibold(ui, label, 14.0);
        check(ui, replace, label);
        let [keys, scope, admin] = explanation(thai);
        ui.label(RichText::new(keys).size(13.0).color(tokens::TEXT_2));
        ui.label(RichText::new(scope).size(13.0).color(tokens::MUTED));
        ui.label(RichText::new(admin).size(13.0).color(tokens::MUTED));
        if *replace && !starts_with_windows {
            ui.horizontal(|ui| {
                ui.label(if thai {
                    "ให้ปุ่มใช้ได้ทุกครั้งที่เปิดเครื่อง:"
                } else {
                    "To have the keys after every start:"
                });
                let button = if thai {
                    "เปิด SnaprKaps พร้อม Windows"
                } else {
                    "Start SnaprKaps with Windows"
                };
                start = ui.button(button).clicked();
            });
        }
    });
    start
}
