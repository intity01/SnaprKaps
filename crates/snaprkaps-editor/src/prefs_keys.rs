//! One shortcut as a row in Setup, and what is said about a key that cannot be used; the
//! Shortcuts tab is in `prefs_shortcuts.rs`.

use egui::{Color32, RichText};
use snaprkaps_settings::{
    field_label, issue_message, printscreen_advisory, validate_all, windows_reserved, Hotkey,
    KeyScope, Settings, ShortcutIssue, ShortcutIssueKind,
};

use crate::fields;
use crate::prefs_bridge::PrefsHost;
pub use crate::prefs_key_state::KeyManagerState;
use crate::prefs_key_state::Probe;
use crate::prefs_slots::{clear_slot, default_slot, get_slot, set_slot, KeySlot};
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
            km.toggle_recording(slot, host);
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
            km.toggle_try(slot, hk, host);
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
    for (color, text) in messages(slot, cur, km, issues, thai) {
        let mark = if color == tokens::ERROR { '!' } else { '*' };
        ui.colored_label(color, format!("  {mark} {text}"));
    }
}

/// Whether `issue` is about `slot`, as either side of a pair.
pub fn concerns(issue: &ShortcutIssue, slot: KeySlot) -> bool {
    let field = slot.field();
    let other =
        matches!(issue.kind, ShortcutIssueKind::Duplicate { other_field } if other_field == field);
    issue.field == field || other
}

/// What is wrong with the key of `slot`, each with its colour.
pub fn messages(
    slot: KeySlot,
    cur: Option<Hotkey>,
    km: &KeyManagerState,
    issues: &[ShortcutIssue],
    thai: bool,
) -> Vec<(Color32, String)> {
    let mut out = Vec::new();
    if let Some(hk) = cur.filter(|_| slot.scope() == KeyScope::Global) {
        // A reserved key already has its message among the issues below.
        let probe = km.conflicts.get(&slot).copied();
        if let Some(probe) = probe.filter(|_| windows_reserved(hk).is_none()) {
            let (color, text) = match (probe, thai) {
                (Probe::Taken, true) => (tokens::ERROR, "แอปอื่นใช้ปุ่มนี้อยู่"),
                (Probe::Taken, false) => (
                    tokens::ERROR,
                    "Another app uses this key. Close that app, or click the key and press another.",
                ),
                (Probe::Unknown, true) => (tokens::WARN, "ตรวจไม่ได้ว่าปุ่มนี้ว่างไหม"),
                (Probe::Unknown, false) => {
                    (tokens::WARN, "Could not check whether this key is free")
                }
            };
            out.push((color, text.to_owned()));
        }
        if printscreen_advisory(hk) {
            let text = if thai {
                "หมายเหตุ: บน Windows 11 ปุ่ม PrintScreen อาจถูก Snipping Tool ดักจับไว้"
            } else {
                "If Windows opens its own tool instead, turn on the Print Screen switch."
            };
            out.push((tokens::WARN, text.to_owned()));
        }
    }
    for issue in issues.iter().filter(|issue| concerns(issue, slot)) {
        // Seen from the other side of a pair, the key it repeats is the first one's.
        let seen = match issue.kind {
            ShortcutIssueKind::Duplicate { .. } if issue.field != slot.field() => ShortcutIssue {
                field: slot.field(),
                kind: ShortcutIssueKind::Duplicate {
                    other_field: issue.field,
                },
            },
            _ => issue.clone(),
        };
        out.push((tokens::ERROR, issue_message(&seen, thai)));
    }
    out
}
