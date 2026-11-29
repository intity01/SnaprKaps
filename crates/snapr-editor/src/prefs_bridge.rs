//! Host callbacks passed from `snapr-app` to Setup & Settings windows without coupling
//! `snapr-editor` to Win32 tray, registry, or capture internals.

use std::path::PathBuf;
use std::sync::Arc;

use snapr_settings::{
    is_checked, validate_for_save, FileFingerprint, Hotkey, Settings, StartupState,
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
}

#[derive(Clone, Debug)]
pub enum SaveOutcome {
    Saved {
        fingerprint: FileFingerprint,
        settings: Box<Settings>,
    },
    ExternalChange,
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
    pub is_store: bool,
    pub updater_present: bool,
    pub open_apps: Arc<dyn Fn() -> Vec<AppCandidate> + Send + Sync>,
    pub probe_hotkey: Arc<dyn Fn(Hotkey) -> bool + Send + Sync>,
    pub arm_try: Arc<dyn Fn(Option<Hotkey>) + Send + Sync>,
    pub take_try_heard: Arc<dyn Fn() -> bool + Send + Sync>,
    pub apply_settings: ApplySettingsFn,
    pub refresh_startup: Arc<dyn Fn() -> StartupState + Send + Sync>,
    pub set_startup: Arc<dyn Fn(bool) -> Result<StartupState, String> + Send + Sync>,
    pub open_windows_startup: Arc<dyn Fn() + Send + Sync>,
    pub open_settings_folder: Arc<dyn Fn() + Send + Sync>,
    pub launch_updater: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
    pub request_borderless: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
}

pub fn commit_setup(
    host: &PrefsHost,
    settings: &mut Settings,
    fp: &mut Option<FileFingerprint>,
    start_with_windows: bool,
    startup_state: &StartupState,
    thai: bool,
) -> Result<(), String> {
    let errs = validate_for_save(settings, thai);
    if let Some((_, first)) = errs.first() {
        return Err(first.clone());
    }
    match (host.apply_settings)(settings.clone(), *fp, true)? {
        SaveOutcome::Saved {
            fingerprint,
            settings: saved,
        } => {
            *fp = Some(fingerprint);
            *settings = *saved;
            if start_with_windows != is_checked(startup_state) {
                let _ = (host.set_startup)(start_with_windows)?;
            }
            Ok(())
        }
        SaveOutcome::ExternalChange => Err("Settings file changed externally.".into()),
    }
}
