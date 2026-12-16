//! Small movements in the Settings window, off when Windows' own animations are off.

use windows::core::BOOL;
use windows::Win32::UI::WindowsAndMessaging::{
    SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
};

fn windows_animates() -> bool {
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

/// `target`, reached over a moment whenever it changes. Repaints only while it moves.
pub fn glide(ui: &egui::Ui, name: &str, target: f32) -> f32 {
    let time = if windows_animates() { 0.22 } else { 0.0 };
    let at = ui
        .ctx()
        .animate_value_with_time(ui.id().with(name), target, time);
    let scale = ui.ctx().pixels_per_point();
    (at * scale).round() / scale
}
