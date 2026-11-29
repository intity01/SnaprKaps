//! Thread-safe bridge from `PrefsView` (editor thread) to the main UI thread so
//! `RegisterHotKey`/`UnregisterHotKey`, settings saves, and tray refreshes run safely on UI thread.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use snapr_editor::{AppCandidate, PrefsHost, SaveOutcome};
use snapr_settings::{FileFingerprint, Hotkey, Settings};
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
    },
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
        is_store: startup_win::has_package_identity(),
        updater_present: startup_win::updater_exe().is_some(),
        open_apps: Arc::new(|| {
            snapr_capture::apps::open_apps(std::process::id())
                .into_iter()
                .map(|a| AppCandidate {
                    exe_name: a.exe_name,
                    display_name: a.display_name,
                })
                .collect()
        }),
        probe_hotkey: Arc::new(move |hk| {
            let (tx, rx) = channel();
            post(raw, UiReq::Probe(hk, tx));
            rx.recv_timeout(Duration::from_millis(500)).unwrap_or(true)
        }),
        arm_try: Arc::new(move |target| {
            TRY_HEARD.store(false, Ordering::SeqCst);
            post(raw, UiReq::ArmTry(target));
        }),
        take_try_heard: Arc::new(|| TRY_HEARD.swap(false, Ordering::SeqCst)),
        apply_settings: Arc::new(move |settings, fp, force| {
            let (tx, rx) = channel();
            post(
                raw,
                UiReq::Apply {
                    settings: Box::new(settings),
                    fp,
                    force,
                    reply: tx,
                },
            );
            rx.recv_timeout(Duration::from_secs(3))
                .map_err(|_| "Timed out waiting for UI thread to apply settings.".to_string())?
        }),
        refresh_startup: Arc::new(startup_win::read_startup_state),
        set_startup: Arc::new(startup_win::set_startup_enabled),
        open_windows_startup: Arc::new(startup_win::open_windows_startup_settings),
        open_settings_folder: Arc::new(move || {
            if let Some(p) = &folder_path {
                startup_win::open_settings_location(p);
            }
        }),
        launch_updater: Arc::new(startup_win::launch_updater),
        request_borderless: Arc::new(startup_win::request_borderless_access),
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
            } => {
                let _ = reply.send(app.apply_settings(*settings, fp, force));
            }
        }
    }
}
