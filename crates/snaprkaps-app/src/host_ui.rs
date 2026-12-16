//! Localization, animation check, and async warning/error dialogs for the host window.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, PostMessageW, SystemParametersInfoW, IDYES, MB_ICONERROR, MB_ICONWARNING, MB_OK,
    MB_TOPMOST, MB_YESNO, MESSAGEBOX_RESULT, MESSAGEBOX_STYLE, SPI_GETCLIENTAREAANIMATION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};
use windows_core::{w, HSTRING, PCWSTR};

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

/// Whether Windows' "Transparency effects" setting is on. Off asks for solid surfaces.
pub fn system_transparency() -> bool {
    let mut on = 1u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    // SAFETY: reads one DWORD into the live `on`, with its size given.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut on as *mut u32).cast()),
            Some(&mut size),
        )
    };
    read.is_err() || on != 0
}

/// The interface is English only (owner decision 2026-12-15, SNAPR-017), whatever language Windows uses.
/// The Thai strings behind `pick` stay until a later cleanup removes them.
pub fn thai_ui() -> bool {
    false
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

pub fn warn_async(text: String) {
    crate::applog::warn(&text);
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

/// A Yes/No box on its own thread; Yes posts `msg` with `wparam` to `owner`.
pub fn ask_async(owner: HWND, text: String, msg: u32, wparam: usize) {
    crate::applog::warn(&text);
    let raw = owner.0 as isize;
    let _ = std::thread::Builder::new()
        .name("snaprkaps-ask".into())
        .spawn(move || {
            let answer = message_box(&text, MB_ICONWARNING | MB_TOPMOST | MB_YESNO);
            crate::applog::info(&format!("startup notice answered yes={}", answer == IDYES));
            if answer == IDYES {
                let hwnd = HWND(raw as *mut core::ffi::c_void);
                // SAFETY: PostMessageW is thread-safe; a stale handle only makes the call fail.
                let _ = unsafe { PostMessageW(Some(hwnd), msg, WPARAM(wparam), LPARAM(0)) };
            }
        });
}

pub fn warn(text: &str) {
    crate::applog::warn(text);
    message_box(text, MB_ICONWARNING);
}

pub fn fatal(text: &str) {
    crate::applog::error(text);
    message_box(text, MB_ICONERROR);
}

fn message_box(text: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text = HSTRING::from(text);
    let buttons = if style.0 & MB_YESNO.0 != 0 {
        style
    } else {
        MB_OK | style
    };
    let caption = HSTRING::from(format!("SnaprKaps{}", crate::config::channel().badge()));
    // SAFETY: a modal message box with valid strings.
    unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), &caption, buttons) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_ui_is_used_on_every_windows_language() {
        assert!(!thai_ui());
        assert_eq!(pick("ไทย", "English"), "English");
    }
}
