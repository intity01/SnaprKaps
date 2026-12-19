//! What Windows' settings say about movement and see-through surfaces, and the small movements
//! in the Settings window.

use windows::core::{w, BOOL};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

pub fn windows_animates() -> bool {
    let mut on = BOOL(1);
    // SAFETY: this query writes one BOOL to the pointer, which outlives the call.
    let asked = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut on).cast()),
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

/// `target`, reached over a moment whenever it changes. Repaints only while it moves.
pub fn glide(ui: &egui::Ui, name: &str, target: f32) -> f32 {
    let time = if windows_animates() { 0.22 } else { 0.0 };
    let at = ui
        .ctx()
        .animate_value_with_time(ui.id().with(name), target, time);
    let scale = ui.ctx().pixels_per_point();
    (at * scale).round() / scale
}
