//! The hidden main window: single instance, global hotkeys, tray icon and the message loop.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use snaprkaps_capture::monitors;
use snaprkaps_editor::PrefsPage;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, WPARAM,
};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, HSTRING, PCWSTR};

use crate::app::App;
use crate::hotkey::{action_for, hotkey_label, register_initial, HotkeyAction};
use crate::trace::Trace;
use crate::{config, prefs_rpc, tray, Options};

pub const WM_TRAY: u32 = WM_APP + 1;
/// Posted from a capture thread when a monitor frame has arrived.
const WM_FRAMES: u32 = WM_APP + 2;
/// Posted by the toast when it is clicked.
const WM_TOAST_CLICKED: u32 = WM_APP + 3;
/// Posted when a problem is waiting to be shown (auto-save, the editor).
const WM_SAVE_FAILED: u32 = config::WM_PROBLEM;
/// Posted when async app icon extraction finishes.
pub const WM_APP_ICONS: u32 = WM_APP + 7;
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

/// Whether Windows' "Animation effects" setting is on.
pub fn system_animations() -> bool {
    let mut on = windows_core::BOOL(1);
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL to the live pointer.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut on as *mut windows_core::BOOL).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    asked.is_err() || on.as_bool()
}

pub fn thai_ui() -> bool {
    static THAI: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THAI.get_or_init(|| {
        // SAFETY: plain query.
        let lang = unsafe { GetUserDefaultUILanguage() };
        lang & 0x3FF == 0x1E
    })
}

pub fn capture_failed(error: &dyn std::fmt::Display) {
    let what = pick("จับภาพไม่สำเร็จ", "Capture failed");
    warn(&format!("{what}: {error}"));
}

/// `th` on a Thai Windows, otherwise `en`.
pub fn pick<'a>(th: &'a str, en: &'a str) -> &'a str {
    if thai_ui() {
        th
    } else {
        en
    }
}

pub fn run(opts: Options) -> windows_core::Result<()> {
    monitors::enable_per_monitor_dpi();
    // SAFETY: named mutex; the handle lives until the process exits.
    let _mutex = unsafe { CreateMutexW(None, true, w!("Local\\SnaprKaps.single-instance"))? };
    // SAFETY: reads the error left by CreateMutexW on this thread.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }
    let hwnd = create_main_window()?;
    let custom_cfg = opts.settings.is_some();
    let traced = opts.trace.is_some();
    let config::Loaded {
        settings,
        mut problems,
        saver,
        path,
    } = config::load(hwnd, WM_SAVE_FAILED, opts.settings);
    let first_run = !custom_cfg && !traced && path.as_ref().is_some_and(|p| !p.exists());

    register_initial(hwnd, &settings, &mut problems);
    tray::add(hwnd, WM_TRAY, &hotkey_label());
    if !problems.is_empty() {
        let file = path
            .as_ref()
            .map_or("settings.toml".into(), |p| p.display().to_string());
        let head = if thai_ui() {
            format!("ค่าบางข้อใน {file} ใช้ไม่ได้:")
        } else {
            format!("Some settings in {file} were not used:")
        };
        warn_async(format!("{head}\n\n{}", problems.join("\n")));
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
            // Settings requests whose wake-up arrived while the app was busy are caught
            // up on here.
            with_app(|app| {
                app.pump();
                prefs_rpc::drain_requests(hwnd, app);
            });
        }
    }
    tray::remove(hwnd, WM_TRAY);
    // Drop the app here, not in the thread-local destructor at process exit: tearing down its
    // D3D and capture objects there hung ~1.2 s and ended in a fail-fast (0xC0000409).
    APP.with(|a| drop(a.borrow_mut().take()));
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
        config::WM_FILE_SAVED => with_app(|app| app.on_file_saved()),
        prefs_rpc::WM_PREFS_REQ => with_app(|app| prefs_rpc::drain_requests(hwnd, app)),
        WM_SAVE_FAILED => {
            let failures = config::take_failures();
            if !failures.is_empty() {
                warn_async(failures.join("\n"));
            }
        }
        WM_TIMER if wparam.0 == WATCHDOG_TIMER => with_app(|app| app.on_watchdog()),
        // Explorer restarted: the taskbar forgot our icon.
        m if m == taskbar_created() => tray::add(hwnd, WM_TRAY, &hotkey_label()),
        WM_TRAY => match (lparam.0 & 0xFFFF) as u32 {
            WM_LBUTTONUP => with_app(|app| app.begin()),
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                match tray::show_menu(hwnd, &hotkey_label(), thai_ui()) {
                    tray::MENU_CAPTURE => with_app(|app| app.begin()),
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

pub fn start_watchdog(owner: HWND, after: std::time::Duration) {
    // SAFETY: a timer on our own window, no callback.
    unsafe { SetTimer(Some(owner), WATCHDOG_TIMER, after.as_millis() as u32, None) };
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

pub fn warn_async(text: String) {
    static OPEN: AtomicBool = AtomicBool::new(false);
    if OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("snaprkaps-warning".into())
        .spawn(move || {
            message_box(&text, MB_ICONWARNING | MB_TOPMOST);
            OPEN.store(false, Ordering::SeqCst);
        });
    if spawned.is_err() {
        OPEN.store(false, Ordering::SeqCst);
    }
}

pub fn warn(text: &str) {
    message_box(text, MB_ICONWARNING);
}

pub fn fatal(text: &str) {
    message_box(text, MB_ICONERROR);
}

fn message_box(text: &str, icon: MESSAGEBOX_STYLE) {
    let text = HSTRING::from(text);
    // SAFETY: a modal message box with valid strings.
    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), w!("SnaprKaps"), MB_OK | icon) };
}
