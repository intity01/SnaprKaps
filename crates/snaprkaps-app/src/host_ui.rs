//! Localization, animation check, and async warning/error dialogs for the host window.

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, SystemParametersInfoW, MB_ICONERROR, MB_ICONWARNING, MB_OK, MB_TOPMOST,
    MESSAGEBOX_STYLE, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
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
