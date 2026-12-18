//! Host callbacks passed from `snaprkaps-app` to Setup & Settings windows without coupling
//! `snaprkaps-editor` to Win32 tray, registry, or capture internals.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::prefs_conflict::Conflict;
use snaprkaps_settings::{
    describe_error, is_checked, validate_for_save, FileFingerprint, Hotkey, RecordPicks, Settings,
    StartupState,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefsPage {
    Setup,
    Settings,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppCandidate {
    pub exe_name: String,
    pub display_name: String,
    /// The program's own icon, when it has one.
    pub icon: Option<AppPicture>,
}

/// A small picture as premultiplied RGBA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppPicture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Debug)]
pub enum SaveOutcome {
    Saved {
        fingerprint: FileFingerprint,
        settings: Box<Settings>,
    },
    ExternalChange,
    /// The file cannot be parsed; saving again with `force` replaces it.
    Unreadable,
}

pub type ApplySettingsFn = Arc<
    dyn Fn(Settings, Option<FileFingerprint>, bool) -> Result<SaveOutcome, String> + Send + Sync,
>;

#[derive(Clone)]
pub struct PrefsHost {
    pub settings_path: Option<PathBuf>,
    pub settings: Settings,
    pub fingerprint: Option<FileFingerprint>,
    pub startup_state: StartupState,
    pub version: &'static str,
    pub git_hash: &'static str,
    pub is_store: bool,
    pub updater_present: bool,
    pub open_apps: Arc<dyn Fn() -> Vec<AppCandidate> + Send + Sync>,
    /// One program's name and icon, from its path or just its file name.
    pub describe_app: Arc<dyn Fn(&Path) -> AppCandidate + Send + Sync>,
    /// Whether the key is free; `None` when SnaprKaps could not check.
    pub probe_hotkey: Arc<dyn Fn(Hotkey) -> Option<bool> + Send + Sync>,
    pub arm_try: Arc<dyn Fn(Option<Hotkey>) + Send + Sync>,
    pub take_try_heard: Arc<dyn Fn() -> bool + Send + Sync>,
    pub apply_settings: ApplySettingsFn,
    pub refresh_startup: Arc<dyn Fn() -> StartupState + Send + Sync>,
    pub set_startup: Arc<dyn Fn(bool) -> Result<StartupState, String> + Send + Sync>,
    pub open_windows_startup: Arc<dyn Fn() + Send + Sync>,
    pub open_settings_folder: Arc<dyn Fn() + Send + Sync>,
    pub open_url: Arc<dyn Fn(&str) + Send + Sync>,
    pub launch_updater: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    pub request_borderless: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    /// Size and frame rates the recording bar opens with (shared with the bar).
    pub record_picks: Arc<dyn Fn() -> RecordPicks + Send + Sync>,
    pub set_record_picks: Arc<dyn Fn(RecordPicks) + Send + Sync>,
}

/// How finishing Setup went.
#[derive(Debug, PartialEq, Eq)]
pub enum SetupSave {
    Done,
    /// The file changed or cannot be parsed; the user decides before anything is written.
    Conflict(Conflict),
}

thread_local! {
    static SAVES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// How many times this thread's windows saved settings; the Library reloads when it grows.
pub fn saves() -> u32 {
    SAVES.get()
}

pub fn count_save() {
    SAVES.set(SAVES.get().wrapping_add(1));
}

pub fn commit_setup(
    host: &PrefsHost,
    settings: &mut Settings,
    fp: &mut Option<FileFingerprint>,
    start_with_windows: bool,
    startup_state: &StartupState,
    force: bool,
    thai: bool,
) -> Result<SetupSave, String> {
    let errs = validate_for_save(settings, thai);
    if let Some(first) = errs.first() {
        return Err(describe_error(first, thai));
    }
    match (host.apply_settings)(settings.clone(), *fp, force)? {
        SaveOutcome::Saved {
            fingerprint,
            settings: saved,
        } => {
            *fp = Some(fingerprint);
            *settings = *saved;
            count_save();
            if start_with_windows != is_checked(startup_state) {
                let _ = (host.set_startup)(start_with_windows)?;
            }
            Ok(SetupSave::Done)
        }
        SaveOutcome::ExternalChange => Ok(SetupSave::Conflict(Conflict::ChangedOnDisk)),
        SaveOutcome::Unreadable => Ok(SetupSave::Conflict(Conflict::Unreadable)),
    }
}
