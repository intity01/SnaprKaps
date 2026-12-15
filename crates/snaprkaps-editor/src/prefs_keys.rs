//! Shortcut Manager UI: click-to-record, Try-this-shortcut listener, inline conflicts, resets.

use egui::RichText;
use snaprkaps_settings::{
    field_label, issue_message, printscreen_advisory, validate_all, windows_reserved, Hotkey,
    KeyScope, Settings, ShortcutIssue, ShortcutIssueKind,
};

use crate::fields;
use crate::prefs_bridge::PrefsHost;
pub use crate::prefs_key_state::KeyManagerState;
use crate::prefs_key_state::Probe;
use crate::prefs_slots::{
    clear_slot, default_slot, get_slot, set_slot, KeySlot, BAR_ROWS, EDITOR_ROWS, GLOBAL_ROWS,
};
use crate::prefs_ui::rows::{card, heading};
use crate::tokens;

#[allow(clippy::too_many_arguments)]
pub fn show_single_global_row(
    ui: &mut egui::Ui,
    slot: KeySlot,
    settings: &mut Settings,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) {
    let issues = validate_all(settings);
    show_row(ui, slot, settings, km, host, &issues, thai);
}

pub fn show_shortcuts_tab(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) {
    km.poll(host);
    let issues = validate_all(settings);
    ui.horizontal(|ui| {
        let hint = if thai {
            "คลิกปุ่มคีย์ลัดแล้วกดปุ่มใหม่ (Esc เพื่อยกเลิก)"
        } else {
            "Click a shortcut, then press the new keys."
        };
        ui.label(RichText::new(hint).color(tokens::MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let lbl = if thai {
                "คืนค่าเริ่มต้นทั้งหมด"
            } else {
                "Reset all shortcuts"
            };
            if ui.button(lbl).clicked() {
                let d = Settings::default();
                settings.hotkey = d.hotkey;
                settings.hotkey_fullscreen = d.hotkey_fullscreen;
                settings.hotkey_repeat = d.hotkey_repeat;
                settings.hotkey_last_editor = d.hotkey_last_editor;
                settings.hotkey_record = d.hotkey_record;
                settings.bar_keys = d.bar_keys;
                settings.editor_keys = d.editor_keys;
                km.recording = None;
                km.record_error = None;
                km.refresh_probes(settings, host);
            }
        });
    });
    if let Some(err) = &km.record_error {
        ui.colored_label(tokens::ERROR, err);
    }
    ui.add_space(6.0);

    let sections = [
        ("Shortcuts anywhere", "ปุ่มลัดระบบ (Global)", GLOBAL_ROWS),
        ("Capture bar", "แถบเลือกโหมด", BAR_ROWS),
        ("Editor", "หน้าต่าง Editor", EDITOR_ROWS),
    ];
    for (en_title, th_title, rows) in sections {
        card(ui, |ui| {
            heading(ui, if thai { th_title } else { en_title });
            ui.add_space(4.0);
            for &slot in rows {
                show_row(ui, slot, settings, km, host, &issues, thai);
            }
        });
        ui.add_space(8.0);
    }
}

#[allow(clippy::too_many_arguments)]
fn show_row(
    ui: &mut egui::Ui,
    slot: KeySlot,
    settings: &mut Settings,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    issues: &[ShortcutIssue],
    thai: bool,
) {
    let cur = get_slot(settings, slot);
    let def = default_slot(slot);
    let is_rec = km.recording == Some(slot);
    let is_trying = km.try_slot == Some(slot);
    let heard = km.try_heard_at.is_some_and(|(s, _)| s == slot);

    ui.horizontal(|ui| {
        fields::drawn(ui, slot.field());
        let label = field_label(slot.field(), thai);
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.allocate_ui_with_layout(egui::vec2(200.0, 24.0), layout, |ui| {
            ui.set_min_width(200.0);
            ui.label(RichText::new(format!("{label}:")).color(tokens::TEXT));
        });
        let pill = if is_rec {
            if thai {
                "กดปุ่ม..."
            } else {
                "Press keys..."
            }
            .into()
        } else {
            let none = if thai {
                "ไม่ได้ตั้ง"
            } else {
                "None"
            };
            cur.map_or_else(|| none.into(), |h| h.label())
        };
        let rt = if is_rec {
            RichText::new(pill).color(tokens::ON_ACCENT)
        } else {
            RichText::new(pill).monospace()
        };
        let mut btn = egui::Button::new(rt).min_size(egui::vec2(130.0, 24.0));
        if is_rec {
            btn = btn.fill(tokens::ACCENT);
        }
        if ui.add(btn).clicked() {
            km.recording = (!is_rec).then_some(slot);
            km.record_error = None;
            (host.arm_try)(None);
            km.try_slot = None;
        }
        if slot.scope() == KeyScope::Global {
            draw_global_controls(ui, slot, cur, is_trying, heard, km, host, thai);
        }
        if slot.is_optional() && cur.is_some() && ui.button("×").clicked() {
            clear_slot(settings, slot);
            km.refresh_probes(settings, host);
        }
        if let Some(def) = def.filter(|d| cur != Some(*d)) {
            if ui.button("↺").clicked() {
                set_slot(settings, slot, def);
                km.refresh_probes(settings, host);
            }
        }
    });
    show_warnings(ui, slot, cur, km, issues, thai);
}

#[allow(clippy::too_many_arguments)]
fn draw_global_controls(
    ui: &mut egui::Ui,
    slot: KeySlot,
    cur: Option<Hotkey>,
    is_trying: bool,
    heard: bool,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) {
    let try_lbl = match (is_trying, thai) {
        (true, true) => "รอรับปุ่ม...",
        (true, false) => "Listening...",
        (false, true) => "ลองกด",
        (false, false) => "Try",
    };
    if let Some(hk) = cur {
        if ui.button(try_lbl).clicked() {
            km.recording = None;
            if is_trying {
                km.try_slot = None;
                (host.arm_try)(None);
            } else {
                km.try_slot = Some(slot);
                km.try_heard_at = None;
                (host.arm_try)(Some(hk));
            }
        }
    }
    if heard {
        let ok = if thai {
            "✓ ได้ยินแล้ว!"
        } else {
            "✓ Heard!"
        };
        ui.colored_label(tokens::OK, ok);
    }
}

fn show_warnings(
    ui: &mut egui::Ui,
    slot: KeySlot,
    cur: Option<Hotkey>,
    km: &KeyManagerState,
    issues: &[ShortcutIssue],
    thai: bool,
) {
    if slot.scope() == KeyScope::Global {
        if let Some(hk) = cur {
            // A reserved key already has its message among the issues below.
            let probe = km.conflicts.get(&slot).copied();
            if let Some(probe) = probe.filter(|_| windows_reserved(hk).is_none()) {
                let (color, msg) = match (probe, thai) {
                    (Probe::Taken, true) => (tokens::ERROR, "  ! แอปอื่นใช้ปุ่มนี้อยู่"),
                    (Probe::Taken, false) => (tokens::ERROR, "  ! Another app uses this key. Close that app, or click the key and press another."),
                    (Probe::Unknown, true) => (tokens::WARN, "  * ตรวจไม่ได้ว่าปุ่มนี้ว่างไหม"),
                    (Probe::Unknown, false) => {
                        (tokens::WARN, "  * Could not check whether this key is free")
                    }
                };
                ui.colored_label(color, msg);
            }
            if printscreen_advisory(hk) {
                let adv = if thai {
                    "  * หมายเหตุ: บน Windows 11 ปุ่ม PrintScreen อาจถูก Snipping Tool ดักจับไว้"
                } else {
                    "  * If Windows opens its own tool instead, turn on \"Print Screen opens SnaprKaps\" above."
                };
                ui.colored_label(tokens::WARN, adv);
            }
        }
    }
    let field = slot.field();
    for iss in issues {
        let dup = matches!(iss.kind, ShortcutIssueKind::Duplicate { other_field } if other_field == field);
        if iss.field == field || dup {
            ui.colored_label(tokens::ERROR, format!("  ! {}", issue_message(iss, thai)));
        }
    }
}
