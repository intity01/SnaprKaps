//! The banner shown when saving found the file on disk changed, or too broken to edit.

use snaprkaps_settings::FileFingerprint;
use snaprkaps_settings::Settings;

use crate::prefs_bridge::{count_save, PrefsHost, SaveOutcome};
use crate::prefs_keys::KeyManagerState;
use crate::prefs_ui::SettingsState;
use crate::tokens;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    ChangedOnDisk,
    Unreadable,
}

enum Choice {
    Reload,
    Overwrite,
    OpenFolder,
    Dismiss,
}

/// Saves the window's settings; `true` means they are on disk and the window can close.
pub fn save(
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    host: &PrefsHost,
    force: bool,
) -> bool {
    match (host.apply_settings)(settings.clone(), *fingerprint, force) {
        Ok(SaveOutcome::Saved {
            fingerprint: fp,
            settings: saved,
        }) => {
            *fingerprint = Some(fp);
            *settings = *saved;
            count_save();
            st.conflict = None;
            return true;
        }
        Ok(SaveOutcome::ExternalChange) => st.conflict = Some(Conflict::ChangedOnDisk),
        Ok(SaveOutcome::Unreadable) => st.conflict = Some(Conflict::Unreadable),
        Err(e) => st.status = Some(Err(e)),
    }
    false
}

/// The file's bytes can be edited in place (or there is no file).
fn file_is_readable(host: &PrefsHost) -> bool {
    host.settings_path
        .as_deref()
        .and_then(|p| std::fs::read(p).ok())
        .is_none_or(|bytes| snaprkaps_settings::readable(&bytes).is_some())
}

/// Replaces the window's values with the file's; `Err` when it cannot be read.
fn reload(
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    km: &mut KeyManagerState,
    host: &PrefsHost,
) -> Result<(), Conflict> {
    let Some(path) = &host.settings_path else {
        return Ok(());
    };
    let bytes = std::fs::read(path);
    let Some(text) = bytes.as_deref().ok().and_then(snaprkaps_settings::readable) else {
        return Err(Conflict::Unreadable);
    };
    *settings = snaprkaps_settings::parse(text).0;
    *fingerprint = snaprkaps_settings::fingerprint(path).ok().flatten();
    km.refresh_probes(settings, host);
    Ok(())
}

/// What the user chose on the banner, after reloading and dismissing are dealt with: `true`
/// asks the caller to save over the file.
pub fn resolve(
    ui: &mut egui::Ui,
    conflict: &mut Option<Conflict>,
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) -> bool {
    let Some(current) = *conflict else {
        return false;
    };
    match banner(ui, current, thai) {
        Some(Choice::Reload) => *conflict = reload(settings, fingerprint, km, host).err(),
        Some(Choice::OpenFolder) => (host.open_settings_folder)(),
        Some(Choice::Dismiss) => *conflict = None,
        Some(Choice::Overwrite) => {
            // A file that broke after the first warning gets its own warning first.
            if current == Conflict::ChangedOnDisk && !file_is_readable(host) {
                *conflict = Some(Conflict::Unreadable);
            } else {
                return true;
            }
        }
        None => {}
    }
    false
}

fn banner(ui: &mut egui::Ui, conflict: Conflict, thai: bool) -> Option<Choice> {
    let pick = |th: &'static str, en: &'static str| if thai { th } else { en };
    let mut choice = None;
    tokens::card_frame().show(ui, |ui| {
        let text = match conflict {
            Conflict::ChangedOnDisk => pick(
                "ไฟล์ settings.toml ถูกแก้ไขจากภายนอก",
                "settings.toml changed on disk outside this window.",
            ),
            Conflict::Unreadable => pick(
                "ไฟล์ settings.toml เสียจนแก้ไม่ได้ ถ้าแทนที่ ข้อความเดิมในไฟล์จะหายทั้งหมด",
                "settings.toml is broken. Replacing it discards everything in the old file.",
            ),
        };
        ui.colored_label(tokens::WARN, text);
        ui.horizontal(|ui| {
            let (first, label, overwrite) = match conflict {
                Conflict::ChangedOnDisk => (
                    Choice::Reload,
                    pick("โหลดใหม่จากไฟล์", "Reload from disk"),
                    pick("เขียนทับไฟล์", "Overwrite anyway"),
                ),
                Conflict::Unreadable => (
                    Choice::OpenFolder,
                    pick("เปิดโฟลเดอร์", "Open folder"),
                    pick("แทนที่ไฟล์", "Replace the file"),
                ),
            };
            if ui.button(label).clicked() {
                choice = Some(first);
            }
            if ui.button(overwrite).clicked() {
                choice = Some(Choice::Overwrite);
            }
            if ui.button(pick("ยกเลิก", "Cancel")).clicked() {
                choice = Some(Choice::Dismiss);
            }
        });
    });
    ui.add_space(4.0);
    choice
}

/// The settings window's banner; `true` means a save went through.
pub fn show(
    ui: &mut egui::Ui,
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
    thai: bool,
) -> bool {
    let before = st.conflict;
    if resolve(ui, &mut st.conflict, settings, fingerprint, km, host, thai) {
        return save(settings, fingerprint, st, host, true);
    }
    if st.conflict != before {
        st.status = None;
    }
    false
}
