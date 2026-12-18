//! The hidden main window: single instance, global hotkeys, tray icon and the message loop.

use std::cell::RefCell;

use snaprkaps_capture::monitors;
use snaprkaps_editor::PrefsPage;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, HSTRING};

use crate::app::App;
pub use crate::host_ui::*;
use crate::hotkey::{
    action_for, hotkey_label, record_hotkey_label, register_initial, HotkeyAction,
};
use crate::startup_notice::{compose, NoticeAction, StartupFacts};
use crate::trace::Trace;
use crate::{applog, config, legacy_proc, migrate, prefs_rpc, tray, Options};

pub const WM_TRAY: u32 = WM_APP + 1;
/// Posted from a capture thread when a monitor frame has arrived.
const WM_FRAMES: u32 = WM_APP + 2;
/// Posted by the toast when it is clicked.
const WM_TOAST_CLICKED: u32 = WM_APP + 3;
/// Posted when a problem is waiting to be shown (auto-save, the editor).
const WM_SAVE_FAILED: u32 = config::WM_PROBLEM;
/// Posted when async app icon extraction finishes.
pub const WM_APP_ICONS: u32 = WM_APP + 7;
/// Posted when the background screen recording worker finishes.
pub const WM_RECORD_DONE: u32 = WM_APP + 9;
/// Posted by the floating recording bar when a button is clicked or tick fires.
pub const WM_RECORD_CMD: u32 = WM_APP + 10;
/// Posted when the user pressed Yes on the startup notice; `wparam` is the `NoticeAction`.
const WM_NOTICE_ACTION: u32 = WM_APP + 11;
/// Timer that gives up on a capture whose frames never arrive.
const WATCHDOG_TIMER: usize = 1;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with_app(f: impl FnOnce(&mut App)) {
    APP.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            if let Some(app) = a.as_mut() {
                f(app);
            }
        }
    });
}

pub fn run(opts: Options) -> windows_core::Result<()> {
    monitors::enable_per_monitor_dpi();
    let channel = config::channel();
    // SAFETY: named mutex; the handle lives until the process exits.
    let _mutex = unsafe { CreateMutexW(None, true, &HSTRING::from(channel.mutex_name()))? };
    // SAFETY: reads the error left by CreateMutexW on this thread.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }
    applog::init(config::log_dir());
    applog::info(&format!(
        "start {} ({}) {:?}",
        env!("CARGO_PKG_VERSION"),
        env!("SNAPRKAPS_BUILD"),
        channel
    ));
    let hwnd = create_main_window()?;
    let custom_cfg = opts.settings.is_some();
    let traced = opts.trace.is_some();
    if !custom_cfg && !traced {
        migrate::run(config::settings_path().as_ref());
    }
    let config::Loaded {
        settings,
        mut problems,
        saver,
        path,
    } = config::load(hwnd, WM_SAVE_FAILED, opts.settings);
    let first_run = !custom_cfg && !traced && path.as_ref().is_some_and(|p| !p.exists());

    let shortcut_failed = register_initial(hwnd, &settings, &mut problems);
    tray::add(hwnd, WM_TRAY, &hotkey_label());
    let file = path
        .as_ref()
        .map_or("settings.toml".into(), |p| p.display().to_string());
    let notice = compose(&StartupFacts {
        problems: &problems,
        file: &file,
        shortcut_failed,
        old_version_running: shortcut_failed && !legacy_proc::running().is_empty(),
        thai: thai_ui(),
    });
    if let Some(n) = notice {
        ask_async(hwnd, n.text, WM_NOTICE_ACTION, n.action as usize);
    }
    let mut app = App::new(
        hwnd,
        Trace::new(opts.trace),
        WM_TOAST_CLICKED,
        settings,
        path,
        saver,
    )?;
    if first_run {
        app.open_settings(PrefsPage::Setup);
    }
    APP.with(|a| *a.borrow_mut() = Some(app));

    let mut msg = MSG::default();
    // SAFETY: the standard message loop for this thread.
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
            // Settings requests whose wake-up arrived while the app was busy are caught up here.
            with_app(|app| {
                app.pump();
                prefs_rpc::drain_requests(hwnd, app);
            });
        }
    }
    tray::remove(hwnd, WM_TRAY);
    with_app(App::on_quit);
    // Drop the app here, not in the thread-local destructor at process exit: tearing down its
    // D3D and capture objects there hung ~1.2 s and ended in a fail-fast (0xC0000409).
    APP.with(|a| drop(a.borrow_mut().take()));
    applog::info("exit");
    Ok(())
}

fn create_main_window() -> windows_core::Result<HWND> {
    // SAFETY: class registration and creation of a never-shown window with static strings.
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: instance,
            lpszClassName: w!("SnaprKaps.main"),
            ..Default::default()
        };
        RegisterClassExW(&class);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("SnaprKaps.main"),
            w!("SnaprKaps"),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY => match action_for(wparam.0 as i32) {
            Some(HotkeyAction::Capture) => with_app(|app| app.begin()),
            Some(HotkeyAction::Fullscreen) => with_app(|app| app.begin_fullscreen()),
            Some(HotkeyAction::Repeat) => with_app(|app| app.begin_repeat()),
            Some(HotkeyAction::LastEditor) => with_app(|app| app.open_last_in_editor()),
            Some(HotkeyAction::Record) => with_app(|app| app.on_record_hotkey()),
            Some(HotkeyAction::TryHeard) => prefs_rpc::mark_try_heard(),
            None => {}
        },
        crate::win_keys::WM_CAPTURE_KEY => {
            if let Some(key) = crate::win_keys::decode(wparam.0) {
                with_app(|app| app.on_capture_key(key, lparam.0));
            }
        }
        WM_FRAMES => with_app(|app| app.on_frames()),
        WM_APP_ICONS => with_app(|app| app.on_app_icons()),
        WM_TOAST_CLICKED => with_app(|app| app.on_toast_clicked()),
        WM_RECORD_CMD => with_app(|app| app.on_record_cmd(wparam.0)),
        WM_RECORD_DONE => with_app(|app| app.on_record_done()),
        config::WM_FILE_SAVED => with_app(|app| app.on_file_saved()),
        prefs_rpc::WM_PREFS_REQ => with_app(|app| prefs_rpc::drain_requests(hwnd, app)),
        WM_SAVE_FAILED => {
            let failures = config::take_failures();
            if !failures.is_empty() {
                warn_async(failures.join("\n"));
            }
        }
        WM_NOTICE_ACTION => {
            if wparam.0 == NoticeAction::CloseOldVersion as usize {
                legacy_proc::close_all();
                with_app(|app| app.retry_shortcuts());
            } else {
                with_app(|app| app.open_settings(PrefsPage::Settings));
            }
        }
        WM_TIMER if wparam.0 == WATCHDOG_TIMER => with_app(|app| app.on_watchdog()),
        // Explorer restarted: the taskbar forgot our icon.
        m if m == taskbar_created() => tray::add(hwnd, WM_TRAY, &hotkey_label()),
        WM_TRAY => match (lparam.0 & 0xFFFF) as u32 {
            WM_LBUTTONUP => with_app(|app| app.begin()),
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                let recording =
                    APP.with(|a| a.borrow().as_ref().is_some_and(|app| app.is_recording()));
                match tray::show_menu(
                    hwnd,
                    &hotkey_label(),
                    &record_hotkey_label(),
                    recording,
                    thai_ui(),
                ) {
                    tray::MENU_CAPTURE => with_app(|app| app.begin()),
                    tray::MENU_RECORD => with_app(|app| app.begin_record()),
                    tray::MENU_STOP_RECORD => with_app(|app| app.stop_recording()),
                    tray::MENU_LIBRARY => with_app(|app| app.open_library()),
                    tray::MENU_SETTINGS => with_app(|app| app.open_settings(PrefsPage::Settings)),
                    // SAFETY: exits message loop cleanly.
                    tray::MENU_EXIT => unsafe { PostQuitMessage(0) },
                    _ => {}
                }
            }
            _ => {}
        },
        // SAFETY: ends the message loop.
        WM_DESTROY => unsafe { PostQuitMessage(0) },
        // SAFETY: default handling for everything else.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

fn taskbar_created() -> u32 {
    use std::sync::OnceLock;
    static MSG: OnceLock<u32> = OnceLock::new();
    // SAFETY: registers (or looks up) a system-wide message name.
    *MSG.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

#[cfg_attr(feature = "record-demo", allow(dead_code))]
pub fn start_watchdog(owner: HWND, after: std::time::Duration) {
    // SAFETY: a timer on our own window, no callback.
    unsafe { SetTimer(Some(owner), WATCHDOG_TIMER, after.as_millis() as u32, None) };
}

pub fn exclude_from_capture(hwnd: HWND) {
    #[cfg(not(feature = "record-demo"))]
    // SAFETY: `hwnd` is a live top-level window owned by this process.
    if let Err(e) = unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) } {
        crate::applog::error(&format!("a window of the app will show in captures: {e}"));
    }
    #[cfg(feature = "record-demo")]
    let _ = hwnd;
}

pub fn stop_watchdog(owner: HWND) {
    // SAFETY: removing our own timer; harmless if it is not set.
    let _ = unsafe { KillTimer(Some(owner), WATCHDOG_TIMER) };
}

pub fn frame_waker(owner: HWND) -> impl Fn() + Send + Clone + 'static {
    let raw = owner.0 as isize;
    move || {
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        // SAFETY: PostMessageW is thread-safe; a stale handle only makes the call fail.
        let _ = unsafe { PostMessageW(Some(hwnd), WM_FRAMES, WPARAM(0), LPARAM(0)) };
    }
}
