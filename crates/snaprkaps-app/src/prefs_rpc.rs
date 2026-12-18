//! Thread-safe bridge from `PrefsView` (editor thread) to the main UI thread so
//! `RegisterHotKey`/`UnregisterHotKey`, settings saves, and tray refreshes run safely on UI thread.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use snaprkaps_capture::app_names;
use snaprkaps_editor::{AppCandidate, AppPicture, LibraryHost, PrefsHost, PrefsPage, SaveOutcome};
use snaprkaps_settings::{FileFingerprint, Hotkey, Settings};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use crate::app::App;
use crate::{hotkey, startup_win};

pub const WM_PREFS_REQ: u32 = WM_APP + 6;

static TRY_HEARD: AtomicBool = AtomicBool::new(false);
static QUEUE: Mutex<VecDeque<UiReq>> = Mutex::new(VecDeque::new());

pub fn mark_try_heard() {
    TRY_HEARD.store(true, Ordering::SeqCst);
}

enum UiReq {
    Probe(Hotkey, Sender<bool>),
    ArmTry(Option<Hotkey>),
    Apply {
        settings: Box<Settings>,
        fp: Option<FileFingerprint>,
        force: bool,
        reply: Sender<Result<SaveOutcome, String>>,
        claim: Arc<Claim>,
    },
    BeginCapture,
    BeginRecord,
    OpenSettings,
}

/// Decides once whether a request is carried out: the UI thread takes it, or the window
/// that gave up waiting cancels it.
#[derive(Default)]
struct Claim(AtomicBool);

impl Claim {
    /// True for the first caller only.
    fn claim(&self) -> bool {
        !self.0.swap(true, Ordering::SeqCst)
    }
}

fn post(owner_raw: isize, req: UiReq) {
    if let Ok(mut q) = QUEUE.lock() {
        q.push_back(req);
    }
    let hwnd = HWND(owner_raw as *mut core::ffi::c_void);
    // SAFETY: PostMessageW is thread-safe; a closed window simply fails the call.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_PREFS_REQ, WPARAM(0), LPARAM(0)) };
}

pub fn build_host(
    owner: HWND,
    settings_path: Option<PathBuf>,
    settings: Settings,
    fingerprint: Option<FileFingerprint>,
) -> PrefsHost {
    let raw = owner.0 as isize;
    let folder_path = settings_path.clone();

    PrefsHost {
        settings_path,
        settings,
        fingerprint,
        startup_state: startup_win::read_startup_state(),
        version: env!("CARGO_PKG_VERSION"),
        git_hash: option_env!("SNAPRKAPS_GIT_HASH").unwrap_or("dev"),
        is_store: startup_win::has_package_identity(),
        updater_present: startup_win::updater_exe().is_some(),
        open_apps: Arc::new(open_app_choices),
        describe_app: Arc::new(describe_app),
        probe_hotkey: Arc::new(move |hk| {
            let (tx, rx) = channel();
            post(raw, UiReq::Probe(hk, tx));
            rx.recv_timeout(Duration::from_millis(500)).ok()
        }),
        arm_try: Arc::new(move |target| {
            TRY_HEARD.store(false, Ordering::SeqCst);
            post(raw, UiReq::ArmTry(target));
        }),
        take_try_heard: Arc::new(|| TRY_HEARD.swap(false, Ordering::SeqCst)),
        apply_settings: Arc::new(move |settings, fp, force| {
            let (tx, rx) = channel();
            let claim = Arc::new(Claim::default());
            post(
                raw,
                UiReq::Apply {
                    settings: Box::new(settings),
                    fp,
                    force,
                    reply: tx,
                    claim: Arc::clone(&claim),
                },
            );
            let late = || {
                crate::host::pick(
                    "บันทึกการตั้งค่าไม่ทันเวลา ยังไม่ได้บันทึก ลองอีกครั้ง",
                    "SnaprKaps was busy; nothing was saved. Try again.",
                )
                .to_string()
            };
            match rx.recv_timeout(Duration::from_secs(3)) {
                Ok(done) => done,
                // Cancelled before the UI thread took it: it will not be applied.
                Err(_) if claim.claim() => Err(late()),
                // Already being applied: its answer is the truth.
                Err(_) => rx.recv().map_err(|_| late())?,
            }
        }),
        refresh_startup: Arc::new(startup_win::read_startup_state),
        set_startup: Arc::new(startup_win::set_startup_enabled),
        open_windows_startup: Arc::new(startup_win::open_windows_startup_settings),
        open_settings_folder: Arc::new(move || {
            if let Some(p) = &folder_path {
                startup_win::open_settings_location(p);
            }
        }),
        open_url: Arc::new(crate::reveal::open_https_url),
        launch_updater: Arc::new(startup_win::launch_updater),
        request_borderless: Arc::new(crate::borderless_access::request_borderless_access),
        record_picks: Arc::new(crate::rec::picks::load_picks_text),
        set_record_picks: Arc::new(|t| crate::rec::picks::save_picks_text(&t)),
    }
}

/// `file` is where the settings are saved, for an open Library to read them again.
pub fn build_library_host(owner: HWND, settings: &Settings, file: Option<PathBuf>) -> LibraryHost {
    let raw = owner.0 as isize;
    let folder = crate::config::screenshots_folder(settings);
    let clips_folder = crate::config::clips_folder(settings);
    let roots = [folder.clone(), clips_folder.clone()];
    LibraryHost {
        folder,
        clips_folder,
        autosave_enabled: settings.autosave,
        new_capture: Arc::new(move || post(raw, UiReq::BeginCapture)),
        new_record: Arc::new(move || post(raw, UiReq::BeginRecord)),
        open_settings: Arc::new(move || post(raw, UiReq::OpenSettings)),
        reveal_in_explorer: Arc::new(crate::reveal::in_explorer),
        open_external: Arc::new(crate::reveal::open_path),
        trash_file: Arc::new(move |p| {
            let root = roots.iter().find(|r| p.starts_with(r)).unwrap_or(&roots[0]);
            crate::reveal::trash_file_in(root, p)
        }),
        latest: {
            let settings = settings.clone();
            Arc::new(move || {
                let now = file.as_deref().map(|f| snaprkaps_settings::load(f).0);
                let owner = HWND(raw as *mut core::ffi::c_void);
                build_library_host(owner, now.as_ref().unwrap_or(&settings), file.clone())
            })
        },
    }
}

/// The open apps for the pin picker, each once.
fn open_app_choices() -> Vec<AppCandidate> {
    let mut choices: Vec<AppCandidate> = Vec::new();
    for app in snaprkaps_capture::apps::open_apps(std::process::id()) {
        if !choices.iter().any(|c| c.exe_name == app.exe_name) {
            choices.push(choice(app.exe_name, &app.exe_path));
        }
    }
    choices
}

/// A program that may not be open, from its path or just its file name.
fn describe_app(program: &Path) -> AppCandidate {
    let exe = program.file_name().unwrap_or_default().to_string_lossy();
    let found = if program.is_absolute() {
        None
    } else {
        app_names::installed_path(&exe)
    };
    choice(exe.into_owned(), found.as_deref().unwrap_or(program))
}

/// Its own name, and its icon when it has one.
fn choice(exe_name: String, path: &Path) -> AppCandidate {
    let target = vec![(exe_name.clone(), path.to_path_buf())];
    let icon = snaprkaps_capture::icons::extract_icons(target).pop();
    AppCandidate {
        exe_name,
        display_name: app_names::app_name(path),
        icon: icon.map(|i| {
            let mut rgba = i.bgra;
            rgba.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
            AppPicture {
                width: i.width,
                height: i.height,
                rgba,
            }
        }),
    }
}

pub fn drain_requests(owner: HWND, app: &mut App) {
    let items: Vec<UiReq> = QUEUE
        .lock()
        .map(|mut q| q.drain(..).collect())
        .unwrap_or_default();
    for req in items {
        match req {
            UiReq::Probe(hk, reply) => {
                let _ = reply.send(hotkey::probe_hotkey(owner, hk));
            }
            UiReq::ArmTry(target) => {
                hotkey::arm_try(owner, target);
            }
            UiReq::Apply {
                settings,
                fp,
                force,
                reply,
                claim,
            } => {
                if claim.claim() {
                    let _ = reply.send(app.apply_settings(*settings, fp, force));
                }
            }
            UiReq::BeginCapture => app.begin(),
            UiReq::BeginRecord => app.begin_record(),
            UiReq::OpenSettings => app.open_settings(PrefsPage::Settings),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Claim;

    #[test]
    fn only_the_first_claim_wins() {
        let claim = Claim::default();
        assert!(claim.claim());
        assert!(!claim.claim());
    }
}
