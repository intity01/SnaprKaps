//! Settings at startup (`%APPDATA%\SnaprKaps\settings.toml`) and the auto-save writer. The file
//! is written only by setup and the settings window (`snaprkaps-settings`).
//! `SnaprKaps --settings <file>` reads another file instead (snaprkaps-bench uses its own).

use std::path::PathBuf;
use std::sync::Mutex;

use snaprkaps_annotate::{Image, Rgba};
use snaprkaps_settings::channel::Channel;
use snaprkaps_settings::{Saver, Settings};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_Pictures, FOLDERID_Videos, SHGetKnownFolderPath, KNOWN_FOLDER_FLAG,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Auto-save failures waiting to be shown on the UI thread.
static FAILURES: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Files the editor saved, waiting for their toast on the UI thread.
static SAVED: Mutex<Vec<(PathBuf, Image)>> = Mutex::new(Vec::new());

/// Posted to the main window when there is a problem to show (see `take_failures`).
pub const WM_PROBLEM: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 4;
/// Posted to the main window when the editor saved a file.
pub const WM_FILE_SAVED: u32 = windows::Win32::UI::WindowsAndMessaging::WM_APP + 5;

/// Queues each file the editor saves and wakes the UI thread to show its toast.
pub fn saved_hook(owner: HWND) -> snaprkaps_editor::SavedHook {
    let raw = owner.0 as isize;
    std::sync::Arc::new(move |path, image| {
        if let Ok(mut s) = SAVED.lock() {
            s.push((path, image));
        }
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        // SAFETY: PostMessageW is thread-safe; a stale handle only makes the call fail.
        let _ = unsafe { PostMessageW(Some(hwnd), WM_FILE_SAVED, WPARAM(0), LPARAM(0)) };
    })
}

/// Passes a problem (the editor could not open, a file could not be written) to the UI
/// thread, which shows it in a warning box.
pub fn problem_hook(owner: HWND) -> snaprkaps_editor::ProblemHook {
    let raw = owner.0 as isize;
    std::sync::Arc::new(move |msg| {
        if let Ok(mut f) = FAILURES.lock() {
            f.push(msg);
        }
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        // SAFETY: PostMessageW is thread-safe; a stale handle only makes the call fail.
        let _ = unsafe { PostMessageW(Some(hwnd), WM_PROBLEM, WPARAM(0), LPARAM(0)) };
    })
}

/// Files saved since the last call.
pub fn take_saved() -> Vec<(PathBuf, Image)> {
    SAVED
        .lock()
        .map(|mut s| std::mem::take(&mut *s))
        .unwrap_or_default()
}

pub struct Loaded {
    pub settings: Settings,
    /// Problems with the file, to show once.
    pub problems: Vec<String>,
    /// The writer, when auto-save is on.
    pub saver: Option<Saver>,
    /// The file that was read (or would have been).
    pub path: Option<PathBuf>,
}

/// Installed copy or a build out of cargo's `target` folder (decided once, from the exe path).
pub fn channel() -> Channel {
    static CHANNEL: std::sync::OnceLock<Channel> = std::sync::OnceLock::new();
    *CHANNEL.get_or_init(|| {
        std::env::current_exe().map_or(Channel::Installed, |p| Channel::from_exe_path(&p))
    })
}

pub fn settings_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|d| {
        PathBuf::from(d)
            .join(channel().data_dir_name())
            .join("settings.toml")
    })
}

/// `%LOCALAPPDATA%\SnaprKaps\logs` (`SnaprKaps-dev` for a dev build).
pub fn log_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|d| {
        PathBuf::from(d)
            .join(channel().data_dir_name())
            .join("logs")
    })
}

/// Where the recording bar remembers its audio-device picks.
pub fn record_devices_path() -> Option<PathBuf> {
    settings_path().map(|p| p.with_file_name("record_devices.txt"))
}

pub fn make_saver(owner: HWND, failed_msg: u32, settings: &Settings) -> Option<Saver> {
    settings.autosave.then(|| {
        let folder = screenshots_folder(settings);
        let raw = owner.0 as isize;
        Saver::start(folder, move |msg| {
            if let Ok(mut f) = FAILURES.lock() {
                f.push(msg);
            }
            let hwnd = HWND(raw as *mut core::ffi::c_void);
            // SAFETY: PostMessageW is thread-safe; a stale handle only makes the call fail.
            let _ = unsafe { PostMessageW(Some(hwnd), failed_msg, WPARAM(0), LPARAM(0)) };
        })
    })
}

/// Destination folder for auto-saved screenshots.
pub fn screenshots_folder(settings: &Settings) -> PathBuf {
    settings
        .autosave_folder
        .clone()
        .unwrap_or_else(|| known_folder(FOLDERID_Pictures, "Pictures").join("SnaprKaps"))
}

/// Where clips are written, whether or not screenshot auto-save is on (Settings > Record).
pub fn clips_folder(settings: &Settings) -> PathBuf {
    settings
        .record
        .clips_folder
        .clone()
        .unwrap_or_else(|| known_folder(FOLDERID_Videos, "Videos").join("SnaprKaps"))
}

/// Reads the settings and, if auto-save is on, starts its writer. Write failures are queued
/// and `failed_msg` is posted to `owner` so the UI thread can show them.
pub fn load(owner: HWND, failed_msg: u32, file: Option<PathBuf>) -> Loaded {
    let path = file.or_else(settings_path);
    let (settings, problems) = match &path {
        Some(p) => snaprkaps_settings::load(p),
        None => (Settings::default(), Vec::new()),
    };
    let saver = make_saver(owner, failed_msg, &settings);
    Loaded {
        settings,
        problems,
        saver,
        path,
    }
}

/// What every editor window starts with.
pub fn editor_config(
    settings: &Settings,
    saver: Option<Saver>,
    report: Option<snaprkaps_editor::Reporter>,
    saved: Option<snaprkaps_editor::SavedHook>,
    problem: Option<snaprkaps_editor::ProblemHook>,
) -> snaprkaps_editor::Config {
    snaprkaps_editor::Config {
        palette: settings
            .palette
            .iter()
            .map(|c| Rgba(c[0], c[1], c[2], c[3]))
            .collect(),
        width: settings.width,
        frame: settings.frame.clone(),
        keys: settings.editor_keys.clone(),
        saver,
        report,
        saved,
        problem,
    }
}

/// Auto-save failures since the last call.
pub fn take_failures() -> Vec<String> {
    FAILURES
        .lock()
        .map(|mut f| std::mem::take(&mut *f))
        .unwrap_or_default()
}

/// A known user folder such as Pictures or Videos (it may be redirected, e.g. to OneDrive).
fn known_folder(id: windows_core::GUID, fallback: &str) -> PathBuf {
    // SAFETY: the returned string is freed with CoTaskMemFree after copying it.
    unsafe {
        if let Ok(p) = SHGetKnownFolderPath(&id, KNOWN_FOLDER_FLAG(0), None) {
            let s = p.to_string().unwrap_or_default();
            CoTaskMemFree(Some(p.0 as *const _));
            if !s.is_empty() {
                return PathBuf::from(s);
            }
        }
    }
    std::env::var_os("USERPROFILE")
        .map(|h| PathBuf::from(h).join(fallback))
        .unwrap_or_else(|| PathBuf::from(r"C:\"))
}

/// Which sound is on when a recording starts (Settings > Record).
pub fn start_audio(r: &snaprkaps_settings::RecordOptions) -> snaprkaps_record::AudioConfig {
    snaprkaps_record::AudioConfig {
        system: r.system_audio,
        mic: r.mic,
    }
}
