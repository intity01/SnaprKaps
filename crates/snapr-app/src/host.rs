//! The hidden main window: single instance, global hotkey, tray icon and the message loop.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use snapr_capture::monitors;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, HSTRING, PCWSTR};

use crate::app::App;
use crate::config;
use crate::hotkey::{hotkey_label, register_hotkey, HOTKEY_ID};
use crate::trace::Trace;
use crate::Options;

const WM_TRAY: u32 = WM_APP + 1;
/// Posted from a capture thread when a monitor frame has arrived.
const WM_FRAMES: u32 = WM_APP + 2;
/// Posted by the toast when it is clicked.
const WM_TOAST_CLICKED: u32 = WM_APP + 3;
/// Posted when a problem is waiting to be shown (auto-save, the editor).
const WM_SAVE_FAILED: u32 = config::WM_PROBLEM;
/// Timer that gives up on a capture whose frames never arrive.
const WATCHDOG_TIMER: usize = 1;
const MENU_CAPTURE: usize = 1;
const MENU_EXIT: usize = 2;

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
    // SAFETY: named mutex; the handle lives until the process exits.
    let _mutex = unsafe { CreateMutexW(None, true, w!("Local\\snapr.single-instance"))? };
    // SAFETY: reads the error left by CreateMutexW on this thread.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }
    let hwnd = create_main_window()?;
    let config::Loaded {
        settings,
        mut problems,
        saver,
        path,
    } = config::load(hwnd, WM_SAVE_FAILED, opts.settings);
    register_hotkey(hwnd, settings.hotkey, &mut problems);
    add_tray_icon(hwnd);
    if !problems.is_empty() {
        let file = path.map_or("settings.toml".into(), |p| p.display().to_string());
        warn_async(format!(
            "Some settings in {file} were not used:\n\n{}",
            problems.join("\n")
        ));
    }
    let app = App::new(
        hwnd,
        Trace::new(opts.trace),
        WM_TOAST_CLICKED,
        &settings,
        saver,
    )?;
    APP.with(|a| *a.borrow_mut() = Some(app));

    let mut msg = MSG::default();
    // SAFETY: the standard message loop for this thread.
    unsafe {
        // GetMessageW returns -1 on error; only a positive value means "got a message".
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
            with_app(|app| app.pump());
        }
    }
    remove_tray_icon(hwnd);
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
            lpszClassName: w!("snapr.main"),
            ..Default::default()
        };
        RegisterClassExW(&class);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("snapr.main"),
            w!("snapr"),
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

fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        // SAFETY: loading a stock icon.
        hIcon: unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap_or_default(),
        ..Default::default()
    };
    let label = hotkey_label();
    let tip = if label.is_empty() {
        "snapr — click to capture".to_string()
    } else {
        format!("snapr — {label} to capture")
    };
    let tip: Vec<u16> = tip.encode_utf16().collect();
    let n = tip.len().min(nid.szTip.len() - 1);
    nid.szTip[..n].copy_from_slice(&tip[..n]);
    nid
}

fn add_tray_icon(hwnd: HWND) {
    // SAFETY: `tray_data` returns a fully initialised struct for our window.
    let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &tray_data(hwnd)) };
}

fn remove_tray_icon(hwnd: HWND) {
    // SAFETY: as above.
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd)) };
}

fn show_tray_menu(hwnd: HWND) {
    // SAFETY: a popup menu owned by this function, destroyed before returning.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let capture = HSTRING::from(format!("Capture\t{}", hotkey_label()));
        let _ = AppendMenuW(menu, MF_STRING, MENU_CAPTURE, PCWSTR(capture.as_ptr()));
        let _ = AppendMenuW(menu, MF_STRING, MENU_EXIT, w!("Exit"));
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            None,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);
        match cmd.0 as usize {
            MENU_CAPTURE => with_app(|app| app.begin()),
            MENU_EXIT => PostQuitMessage(0),
            _ => {}
        }
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY if wparam.0 as i32 == HOTKEY_ID => with_app(|app| app.begin()),
        WM_FRAMES => with_app(|app| app.on_frames()),
        WM_TOAST_CLICKED => with_app(|app| app.on_toast_clicked()),
        config::WM_FILE_SAVED => with_app(|app| app.on_file_saved()),
        WM_SAVE_FAILED => {
            let failures = config::take_failures();
            if !failures.is_empty() {
                warn_async(failures.join("\n"));
            }
        }
        WM_TIMER if wparam.0 == WATCHDOG_TIMER => with_app(|app| app.on_watchdog()),
        // Explorer restarted: the taskbar forgot our icon.
        m if m == taskbar_created() => add_tray_icon(hwnd),
        WM_TRAY => match (lparam.0 & 0xFFFF) as u32 {
            WM_LBUTTONUP => with_app(|app| app.begin()),
            WM_RBUTTONUP | WM_CONTEXTMENU => show_tray_menu(hwnd),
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

/// Arms the capture watchdog on the main window.
pub fn start_watchdog(owner: HWND, after: std::time::Duration) {
    // SAFETY: a timer on our own window, no callback.
    unsafe { SetTimer(Some(owner), WATCHDOG_TIMER, after.as_millis() as u32, None) };
}

pub fn stop_watchdog(owner: HWND) {
    // SAFETY: removing our own timer; harmless if it is not set.
    let _ = unsafe { KillTimer(Some(owner), WATCHDOG_TIMER) };
}

/// A callback, safe to run on any thread, that wakes the UI thread to collect capture frames.
pub fn frame_waker(owner: HWND) -> impl Fn() + Send + Clone + 'static {
    // A window handle is just a number that any thread may post to; keep it as one so the
    // closure is `Send`.
    let raw = owner.0 as isize;
    move || {
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        // SAFETY: PostMessageW is thread-safe; a stale handle only makes the call fail.
        let _ = unsafe { PostMessageW(Some(hwnd), WM_FRAMES, WPARAM(0), LPARAM(0)) };
    }
}

/// A warning box on its own thread, so capturing keeps working while it is open. At most one
/// is open at a time; a later warning while one is up is dropped (failures repeat anyway).
///
/// Not a tray balloon: on the owner's machine Windows hides balloons from every app
/// (checked 2026-11-23 with a .NET NotifyIcon probe), so a balloon could go unseen.
pub fn warn_async(text: String) {
    static OPEN: AtomicBool = AtomicBool::new(false);
    if OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("snapr-warning".into())
        .spawn(move || {
            message_box(&text, MB_ICONWARNING | MB_TOPMOST);
            OPEN.store(false, Ordering::SeqCst);
        });
    if spawned.is_err() {
        OPEN.store(false, Ordering::SeqCst);
    }
}

/// A non-fatal problem the user should know about.
pub fn warn(text: &str) {
    message_box(text, MB_ICONWARNING);
}

pub fn fatal(text: &str) {
    message_box(text, MB_ICONERROR);
}

fn message_box(text: &str, icon: MESSAGEBOX_STYLE) {
    let text = HSTRING::from(text);
    // SAFETY: a modal message box with valid strings.
    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), w!("snapr"), MB_OK | icon) };
}
