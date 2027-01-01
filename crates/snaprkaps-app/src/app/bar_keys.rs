//! Keyboard shortcuts that work while the overlay is open.

use snaprkaps_core::bar::BarAction;
use snaprkaps_core::CaptureMode;
use snaprkaps_settings::Hotkey;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

use super::bar_flow::{exec_action, rebuild_and_draw};
use super::shape_flow::{next_ratio, next_shape};
use super::App;

fn key_matches(hk: Hotkey, vk: u32, ctrl: bool, alt: bool, shift: bool, win: bool) -> bool {
    hk.vk == vk && hk.ctrl == ctrl && hk.alt == alt && hk.shift == shift && hk.win == win
}

pub(super) fn handle_key(app: &mut App, vk: u32, ctrl: bool, alt: bool, shift: bool, win: bool) {
    let bk = app.settings.bar_keys.clone();
    if key_matches(bk.cancel, vk, ctrl, alt, shift, win)
        || (vk == VK_ESCAPE.0 as u32 && !ctrl && !alt && !shift && !win)
    {
        if app
            .session
            .as_mut()
            .and_then(|s| s.bar_popup.take())
            .is_some()
        {
            rebuild_and_draw(app);
        } else {
            app.finish(None);
        }
        return;
    }
    let pressed = |k: Hotkey| key_matches(k, vk, ctrl, alt, shift, win);
    if key_matches(bk.hide, vk, ctrl, alt, shift, win) {
        toggle_bar(app);
    } else if key_matches(bk.region, vk, ctrl, alt, shift, win) {
        exec_action(app, BarAction::SetMode(CaptureMode::Region));
    } else if key_matches(bk.window, vk, ctrl, alt, shift, win) {
        exec_action(app, BarAction::SetMode(CaptureMode::Window));
    } else if key_matches(bk.fullscreen, vk, ctrl, alt, shift, win) {
        exec_action(app, BarAction::SetMode(CaptureMode::Fullscreen));
    } else if bk.all_screens.is_some_and(pressed) {
        exec_action(app, BarAction::CaptureAllMonitors);
    } else if let Some(idx) = bk.screens.iter().position(|k| k.is_some_and(pressed)) {
        // A key for a monitor that is not connected does nothing.
        let connected = |s: &super::Session| idx < s.desktop.monitors().len();
        if app.session.as_ref().is_some_and(connected) {
            exec_action(app, BarAction::CaptureMonitor(idx));
        }
    } else if bk.shape.is_some_and(pressed) {
        next_shape(app);
    } else if bk.ratio.is_some_and(pressed) {
        next_ratio(app);
    } else {
        for (idx, key) in bk.apps.iter().enumerate() {
            if key_matches(*key, vk, ctrl, alt, shift, win) {
                let target = app.session.as_ref().and_then(|s| {
                    s.bar_layout
                        .items
                        .iter()
                        .filter(|(it, _)| matches!(it.action, BarAction::CaptureApp { .. }))
                        .nth(idx)
                        .map(|(it, _)| it.action.clone())
                });
                if let Some(a) = target {
                    exec_action(app, a);
                }
                break;
            }
        }
    }
}

/// Hides or shows the bar for the rest of this capture; the next one shows it again.
fn toggle_bar(app: &mut App) {
    if let Some(s) = app.session.as_mut() {
        s.bar_hidden = !s.bar_hidden;
        s.bar_popup = None;
        s.bar_click = false;
        app.overlay.set_over_bar(false);
    }
    rebuild_and_draw(app);
}
