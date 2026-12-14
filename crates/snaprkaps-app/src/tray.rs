//! System tray icon and localized menu (Capture / Settings / Exit).

use std::sync::OnceLock;

use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, GetSystemMetrics, LoadIconW,
    LoadImageW, PostMessageW, SetForegroundWindow, TrackPopupMenu, HICON, IDI_APPLICATION,
    IMAGE_ICON, LR_DEFAULTCOLOR, MF_STRING, SM_CXSMICON, SM_CYSMICON, TPM_BOTTOMALIGN,
    TPM_RETURNCMD, TPM_RIGHTALIGN, WM_NULL,
};

pub const MENU_CAPTURE: u32 = 1;
pub const MENU_SETTINGS: u32 = 2;
pub const MENU_EXIT: u32 = 3;
pub const MENU_RECORD: u32 = 4;
pub const MENU_STOP_RECORD: u32 = 5;
pub const MENU_LIBRARY: u32 = 6;

fn stock_icon() -> HICON {
    // SAFETY: loading the stock application icon.
    unsafe { LoadIconW(None, IDI_APPLICATION) }.unwrap_or_default()
}

/// SnaprKaps's icon from the executable (resource 1, see `build.rs`) at the small-icon size, so
/// Windows picks the pixel-grid drawing made for those pixels. Loaded once for the process.
fn app_icon() -> HICON {
    static ICON: OnceLock<usize> = OnceLock::new();
    let raw = *ICON.get_or_init(|| {
        // SAFETY: loading an icon resource of our own module; the handle stays valid until
        // the process ends.
        let own = unsafe {
            GetModuleHandleW(None).and_then(|module| {
                LoadImageW(
                    Some(module.into()),
                    PCWSTR(std::ptr::without_provenance(1)),
                    IMAGE_ICON,
                    GetSystemMetrics(SM_CXSMICON),
                    GetSystemMetrics(SM_CYSMICON),
                    LR_DEFAULTCOLOR,
                )
            })
        };
        match own {
            Ok(handle) => handle.0 as usize,
            Err(_) => stock_icon().0 as usize,
        }
    });
    HICON(raw as *mut _)
}

fn tray_data(hwnd: HWND, callback_msg: u32, label: &str) -> NOTIFYICONDATAW {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: callback_msg,
        hIcon: app_icon(),
        ..Default::default()
    };
    #[cfg(feature = "record-demo")]
    const BRAND: &str = "SnaprKaps [DEMO]";
    #[cfg(not(feature = "record-demo"))]
    const BRAND: &str = "SnaprKaps";
    let badge = crate::config::channel().badge();
    let tip = match (label.is_empty(), crate::host::thai_ui()) {
        (true, false) => format!("{BRAND}{badge} — click to capture"),
        (true, true) => format!("{BRAND}{badge} — คลิกเพื่อจับภาพ"),
        (false, false) => format!("{BRAND}{badge} — {label} to capture"),
        (false, true) => format!("{BRAND}{badge} — กด {label} เพื่อจับภาพ"),
    };
    let units: Vec<u16> = tip.encode_utf16().collect();
    let n = units.len().min(data.szTip.len() - 1);
    data.szTip[..n].copy_from_slice(&units[..n]);
    data
}

pub fn add(hwnd: HWND, callback_msg: u32, label: &str) {
    let data = tray_data(hwnd, callback_msg, label);
    // SAFETY: adding/modifying tray icon for our own live window.
    unsafe {
        if !Shell_NotifyIconW(NIM_ADD, &data).as_bool() {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }
}

pub fn refresh(hwnd: HWND, callback_msg: u32, label: &str) {
    let data = tray_data(hwnd, callback_msg, label);
    // SAFETY: updating tooltip of existing tray icon.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
}

pub fn remove(hwnd: HWND, callback_msg: u32) {
    let data = tray_data(hwnd, callback_msg, "");
    // SAFETY: removing our own tray icon.
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

pub fn show_menu(hwnd: HWND, label: &str, rec_label: &str, recording: bool, thai: bool) -> u32 {
    // SAFETY: creating, tracking, and destroying a popup menu on the tray owner thread.
    unsafe {
        let Ok(menu) = CreatePopupMenu() else {
            return 0;
        };
        let cap_text = match (label.is_empty(), thai) {
            (true, true) => "จับภาพหน้าจอ".to_string(),
            (true, false) => "Capture".to_string(),
            (false, true) => format!("จับภาพหน้าจอ\t{label}"),
            (false, false) => format!("Capture\t{label}"),
        };
        let cap = HSTRING::from(cap_text);
        let _ = AppendMenuW(menu, MF_STRING, MENU_CAPTURE as usize, PCWSTR(cap.as_ptr()));
        if recording {
            let stop = HSTRING::from(if thai {
                "หยุดบันทึกหน้าจอ"
            } else {
                "Stop recording"
            });
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                MENU_STOP_RECORD as usize,
                PCWSTR(stop.as_ptr()),
            );
        } else {
            let rec_text = match (rec_label.is_empty(), thai) {
                (true, true) => "บันทึกหน้าจอ (MP4 / GIF)".to_string(),
                (true, false) => "Record screen (MP4 / GIF)".to_string(),
                (false, true) => format!("บันทึกหน้าจอ\t{rec_label}"),
                (false, false) => format!("Record screen\t{rec_label}"),
            };
            let rec = HSTRING::from(rec_text);
            let _ = AppendMenuW(menu, MF_STRING, MENU_RECORD as usize, PCWSTR(rec.as_ptr()));
        }
        let lib = HSTRING::from(if thai {
            "คลังงาน…"
        } else {
            "Library…"
        });
        let cfg = HSTRING::from(if thai {
            "ตั้งค่า…"
        } else {
            "Settings…"
        });
        let exit = HSTRING::from(if thai { "ออก" } else { "Exit" });
        let _ = AppendMenuW(menu, MF_STRING, MENU_LIBRARY as usize, PCWSTR(lib.as_ptr()));
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            MENU_SETTINGS as usize,
            PCWSTR(cfg.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_STRING, MENU_EXIT as usize, PCWSTR(exit.as_ptr()));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_RIGHTALIGN | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            None,
            hwnd,
            None,
        );
        // Without a message after the menu closes, Windows may dismiss the next tray menu as
        // soon as it opens (documented under TrackPopupMenu).
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        cmd.0 as u32
    }
}
