//! The Settings window (SNAPR-017): a top toolbar of six sections, each setting in one place,
//! and every change applied at once (no Save or Cancel). A change is written when it is valid
//! and the pointer is up; the external-change guard still stops a write over someone else's.

use std::cell::Cell;

use snaprkaps_settings::{
    describe_error, is_checked, validate_for_save, FileFingerprint, RecordPicks, Settings,
    StartupState,
};
use windows::Win32::Foundation::HWND;

use crate::prefs_about::{self, AboutUiState};
use crate::prefs_bridge::{AppCandidate, PrefsHost, PrefsPage};
use crate::prefs_conflict::{self, Conflict};
use crate::prefs_keys::{show_shortcuts_tab, KeyManagerState};
use crate::prefs_tabs::{show_capture_tab, show_files_tab, show_general_tab};
use crate::{prefs_windows_keys, tokens};

#[path = "prefs_fonts.rs"]
pub mod fonts;
#[path = "prefs_record.rs"]
pub mod record;
#[path = "prefs_rows.rs"]
pub mod rows;
#[cfg(test)]
#[path = "prefs_shots.rs"]
mod shots;
#[path = "prefs_titlebar.rs"]
pub mod titlebar;
#[path = "prefs_toolbar.rs"]
pub mod toolbar;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Capture,
    Record,
    Files,
    Shortcuts,
    General,
    About,
}

thread_local! {
    /// The section to show next time Settings comes up (Library and Settings share a thread).
    static REQUESTED: Cell<Option<SettingsTab>> = const { Cell::new(None) };
}

/// Settings opens, or comes forward, at `tab`.
pub fn request_tab(tab: SettingsTab) {
    REQUESTED.set(Some(tab));
}

pub fn take_requested_tab() -> Option<SettingsTab> {
    REQUESTED.take()
}

/// The band behind the title and the tabs where the window has no glass: #2E2E34 at 86%
/// (tokens: glass.window_fill).
const FILL: [f32; 3] = [46.0, 46.0, 52.0];
const FILL_ALPHA: f32 = 0.86;

/// The fill as it looks over `under`; over the ground colour it is the window's solid colour.
pub fn window_fill_over(under: egui::Color32) -> egui::Color32 {
    let [r, g, b] = std::array::from_fn(|i| {
        (FILL[i] * FILL_ALPHA + f32::from(under[i]) * (1.0 - FILL_ALPHA)).round() as u8
    });
    egui::Color32::from_rgb(r, g, b)
}

/// What the window is cleared to, in the linear light the render target takes: nothing when
/// Windows draws its glass there, otherwise the solid colour.
pub fn clear_color(glass: bool) -> [f32; 4] {
    if glass {
        return [0.0; 4];
    }
    egui::Rgba::from(window_fill_over(tokens::GROUND)).to_array()
}

pub struct SettingsState {
    pub tab: SettingsTab,
    pub apps: Vec<AppCandidate>,
    pub startup_state: StartupState,
    pub startup_desired: bool,
    pub conflict: Option<Conflict>,
    pub borderless_status: Option<Result<String, String>>,
    pub status: Option<Result<String, String>>,
    pub switch_to: Option<PrefsPage>,
    pub about: AboutUiState,
    /// The recording bar's size and frame rates (their own file, shared with the bar).
    pub picks: RecordPicks,
    /// What is on disk, as far as this window knows.
    pub saved: Settings,
    /// Values a write was refused for; not tried again until something changes.
    pub refused: Option<Settings>,
    /// The window draws its own title over the toolbar (see `titlebar`).
    pub own_title: bool,
}

impl SettingsState {
    pub fn new(host: &PrefsHost) -> Self {
        Self {
            tab: take_requested_tab().unwrap_or(SettingsTab::Capture),
            apps: (host.open_apps)(),
            startup_state: host.startup_state.clone(),
            startup_desired: is_checked(&host.startup_state),
            conflict: None,
            borderless_status: None,
            status: None,
            switch_to: None,
            about: AboutUiState::default(),
            picks: (host.record_picks)(),
            saved: host.settings.clone(),
            refused: None,
            own_title: false,
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
) {
    let band = ui.max_rect();
    if st.own_title {
        let height = titlebar::HEIGHT + toolbar::HEIGHT;
        let glass = egui::Rect::from_min_size(band.min, egui::vec2(band.width(), height));
        ui.painter().rect_filled(glass, 0.0, titlebar::veil());
        let title = toolbar::TABS.iter().find(|(tab, _)| *tab == st.tab);
        titlebar::draw(ui, band, title.map_or("Settings", |(_, name)| name));
        ui.add_space(titlebar::HEIGHT);
    } else {
        ui.add_space(6.0); // room for the ears above the chosen tab
    }
    ui.spacing_mut().item_spacing.y = 0.0;
    toolbar::show(ui, &mut st.tab, st.own_title);
    let body = egui::Rect::from_min_max(egui::pos2(band.left(), ui.cursor().top()), band.max);
    ui.painter().rect_filled(body, 0.0, tokens::RAISED);
    let line = egui::Stroke::new(1.0_f32, tokens::LINE);
    ui.painter().hline(body.x_range(), body.top() + 0.5, line);

    let inner = body.shrink2(egui::vec2(BODY_MARGIN, 0.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.visuals_mut().panel_fill = tokens::RAISED;
        ui.spacing_mut().item_spacing.y = 8.0;
        show_body(ui, hwnd, settings, fingerprint, st, km, host);
    });
}

/// Space left and right of the settings (the board's 28 points).
const BODY_MARGIN: f32 = 28.0;

#[allow(clippy::too_many_arguments)]
fn show_body(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
) {
    ui.add_space(1.0);
    let (conflict_before, values_before) = (st.conflict, settings.clone());
    if prefs_conflict::show(ui, settings, fingerprint, st, km, host, false) {
        st.saved = settings.clone();
    } else if conflict_before.is_some() && st.conflict.is_none() {
        // Reloaded from the file, or dismissed: either way, nothing to write now.
        if *settings != values_before {
            st.saved = settings.clone();
        }
        st.refused = Some(settings.clone());
    }

    let footer = if st.status.is_some() { 32.0 } else { 0.0 };
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .max_height((ui.available_height() - footer).max(120.0))
        .show(ui, |ui| {
            ui.add_space(20.0);
            draw_tab(ui, hwnd, settings, st, km, host);
            ui.add_space(12.0);
        });

    let pointer_up = !ui.input(|i| i.pointer.any_down());
    if pointer_up && km.recording.is_none() {
        apply_now(settings, fingerprint, st, host);
    }

    match &st.status {
        Some(Ok(msg)) => drop(ui.label(egui::RichText::new(msg).color(tokens::MUTED))),
        Some(Err(err)) => drop(ui.colored_label(tokens::ERROR, err)),
        None => {}
    }
}

/// Writes changed settings when they are valid; an invalid value says which setting it is.
fn apply_now(
    settings: &mut Settings,
    fingerprint: &mut Option<FileFingerprint>,
    st: &mut SettingsState,
    host: &PrefsHost,
) {
    if st.conflict.is_some() || st.refused.as_ref() == Some(settings) {
        return;
    }
    if *settings == st.saved {
        // The refused change was taken back, so its message goes too.
        if st.refused.take().is_some() {
            st.status = None;
        }
        return;
    }
    if let Some(first) = validate_for_save(settings, false).first() {
        st.status = Some(Err(describe_error(first, false)));
        st.refused = Some(settings.clone());
        return;
    }
    if prefs_conflict::save(settings, fingerprint, st, host, false) {
        st.saved = settings.clone();
        st.refused = None;
        st.status = None;
    } else {
        st.refused = Some(settings.clone());
    }
}

/// One section's controls (also drawn by the tests, every tab in turn).
pub fn draw_tab(
    ui: &mut egui::Ui,
    hwnd: HWND,
    settings: &mut Settings,
    st: &mut SettingsState,
    km: &mut KeyManagerState,
    host: &PrefsHost,
) {
    match st.tab {
        SettingsTab::Capture => show_capture_tab(ui, hwnd, settings, st, host),
        SettingsTab::Record => record::show(ui, hwnd, settings, &mut st.picks, host),
        SettingsTab::Files => show_files_tab(ui, hwnd, settings),
        SettingsTab::Shortcuts => {
            let replace = &mut settings.replace_windows_keys;
            // Start with Windows lives in General; the card only points there.
            prefs_windows_keys::card(ui, replace, true, false);
            if *replace && !is_checked(&st.startup_state) {
                see_also(
                    ui,
                    st,
                    "Start with Windows keeps these keys after a restart: see General",
                    SettingsTab::General,
                );
            }
            ui.add_space(8.0);
            show_shortcuts_tab(ui, settings, km, host, false);
        }
        SettingsTab::General => show_general_tab(ui, st, host),
        SettingsTab::About => prefs_about::show_about_tab(ui, hwnd, st, host, false),
    }
}

/// A muted pointer to the one place a setting lives.
pub fn see_also(ui: &mut egui::Ui, st: &mut SettingsState, text: &str, tab: SettingsTab) {
    if ui
        .link(egui::RichText::new(text).color(tokens::MUTED))
        .clicked()
    {
        st.tab = tab;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taking_back_a_refused_change_clears_its_message() {
        let host = crate::fields::tests::host(); // its saves fail
        let mut st = SettingsState::new(&host);
        let mut settings = st.saved.clone();
        settings.width = 9.0;
        apply_now(&mut settings, &mut None, &mut st, &host);
        assert!(matches!(st.status, Some(Err(_))));
        settings = st.saved.clone();
        apply_now(&mut settings, &mut None, &mut st, &host);
        assert!(st.status.is_none() && st.refused.is_none());
    }
}
