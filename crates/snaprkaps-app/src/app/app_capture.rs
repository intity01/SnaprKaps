//! Async icon extraction and per-window WGC capture triggered by Mode Bar app buttons.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::time::Duration;

use snaprkaps_capture::apps::{self, OpenApp};
use snaprkaps_capture::icons::AppIcon;
use snaprkaps_capture::window_capture::{self, WindowCaptureError};
use snaprkaps_capture::{readback, Gpu};
use snaprkaps_core::apps_list::{self, AppGroup};
use snaprkaps_core::bar::BarLayout;
use snaprkaps_core::{CaptureMode, Desktop, Monitor, Point, Rect};
use snaprkaps_overlay::Overlay;
use snaprkaps_settings::Settings;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, PostMessageW};

use super::bar_flow::redraw_active;
use super::{trim_memory, App};

static PENDING_ICONS: Mutex<Vec<AppIcon>> = Mutex::new(Vec::new());

pub fn bar_monitor(desktop: &Desktop, cursor: Option<Point>) -> Monitor {
    cursor
        .and_then(|p| desktop.monitor_at(p))
        .or_else(|| desktop.monitors().iter().find(|m| m.primary))
        .cloned()
        .unwrap_or(Monitor {
            rect: desktop.bounds(),
            dpi: 96,
            primary: true,
        })
}

/// The bar of the next first frame, with what it was built for.
pub type FirstBar = (Monitor, usize, CaptureMode, bool, BarLayout);

/// The open apps in the bar's order.
pub fn listed_apps(settings: &Settings) -> Vec<AppGroup> {
    let (_, windows) = apps::open_app_windows(std::process::id());
    apps_list::group_and_order(windows, &settings.pinned_apps)
}

/// The first frame draws `known`, the apps listed last time: listing them again would delay the
/// overlay. The fresh list replaces it right after that frame.
#[allow(clippy::too_many_arguments)]
pub fn ensure_initial_bar<'a>(
    cache: &'a mut Option<FirstBar>,
    mon: Monitor,
    monitor_count: usize,
    mode: CaptureMode,
    record_mode: bool,
    known: &[AppGroup],
    settings: &Settings,
) -> &'a BarLayout {
    let hit = cache.as_ref().is_some_and(|(m, n, md, rm, _)| {
        *m == mon && *n == monitor_count && *md == mode && *rm == record_mode
    });
    if !hit {
        *cache = None;
    }
    &cache
        .get_or_insert_with(|| {
            let layout = super::bar_view::build_layout(
                mon,
                monitor_count,
                mode,
                known,
                None,
                settings,
                record_mode,
                false,
            );
            (mon, monitor_count, mode, record_mode, layout)
        })
        .4
}

/// Lays out and pre-draws the next first frame's bar, away from the hotkey path.
pub fn warm_first_bar(
    overlay: &mut Overlay,
    desktop: &Desktop,
    mode: CaptureMode,
    known: &[AppGroup],
    settings: &Settings,
) -> FirstBar {
    let mon = bar_monitor(desktop, None);
    let count = desktop.monitors().len();
    let layout =
        super::bar_view::build_layout(mon, count, mode, known, None, settings, false, false);
    let _ = overlay.warm_bar(&layout, mon.dpi);
    (mon, count, mode, false, layout)
}

pub fn spawn_icons(owner: HWND, open_apps: &[OpenApp], groups: &[AppGroup], overlay: &Overlay) {
    let mut seen = BTreeSet::new();
    let mut targets = Vec::new();
    for g in groups.iter().take(16) {
        if !seen.insert(g.exe_name.clone()) || overlay.has_icon(&g.exe_name) {
            continue;
        }
        if let Some(app) = open_apps.iter().find(|a| a.exe_name == g.exe_name) {
            targets.push((app.exe_name.clone(), app.exe_path.clone()));
        }
    }
    if targets.is_empty() {
        return;
    }
    let raw = owner.0 as isize;
    let _ = std::thread::Builder::new()
        .name("snaprkaps-icons".into())
        .spawn(move || {
            let icons = snaprkaps_capture::icons::extract_icons(targets);
            if !icons.is_empty() {
                if let Ok(mut guard) = PENDING_ICONS.lock() {
                    *guard = icons;
                }
                let hwnd = HWND(raw as *mut core::ffi::c_void);
                // SAFETY: PostMessageW is thread-safe; wakes UI thread when icons are ready.
                let _ = unsafe {
                    PostMessageW(Some(hwnd), crate::host::WM_APP_ICONS, WPARAM(0), LPARAM(0))
                };
            }
        });
}

pub fn on_app_icons(app: &mut App) {
    let icons = PENDING_ICONS
        .lock()
        .map(|mut g| std::mem::take(&mut *g))
        .unwrap_or_default();
    if icons.is_empty() {
        return;
    }
    app.overlay.set_icons(&icons);
    redraw_active(app);
    if let Some(s) = app.session.as_mut() {
        if s.timings.icons_ms == 0.0 {
            s.timings.icons_ms = crate::trace::ms(s.t_overlay.elapsed());
        }
    }
}

/// A failed app capture ends in a warning toast, never a dialog that must be closed.
fn notice(app: &App, error: WindowCaptureError) {
    let thai = crate::host::thai_ui();
    let mut at = POINT::default();
    // SAFETY: plain query with a valid out pointer.
    let _ = unsafe { GetCursorPos(&mut at) };
    app.toast
        .show_notice(error.title(thai), error.message(thai), at);
}

pub fn capture_app_window(app: &mut App, hwnd: isize) {
    crate::host::stop_watchdog(app.owner);
    app.overlay.hide();
    let _ = app.session.take();
    app.overlay.reset();

    let gpu = match app.gpu.take() {
        Some(g) if !g.is_lost() => g,
        _ => match Gpu::new() {
            Ok(g) => g,
            Err(e) => {
                notice(app, WindowCaptureError::Os(e.message()));
                return;
            }
        },
    };

    let res = window_capture::capture_window(&gpu, hwnd, Duration::from_secs(1));
    match res {
        Ok(canvas) => {
            let whole = Rect::from_size(0, 0, canvas.width as i32, canvas.height as i32);
            let copied = readback::read_region(&gpu, &canvas, whole)
                .and_then(|mapped| app.put_on_clipboard(mapped));
            match copied {
                Ok(copied) => app.after_copy(copied, None),
                Err(e) => notice(app, WindowCaptureError::Os(e.message())),
            }
        }
        Err(err) => notice(app, err),
    }
    app.gpu = Some(gpu);
    trim_memory();
}

impl App {
    /// Lists the apps again and pre-draws the bar, after the settings changed.
    pub(super) fn prepare_first_bar(&mut self) {
        let desktop = snaprkaps_capture::monitors::current().0;
        self.known_apps = listed_apps(&self.settings);
        self.initial_bar = Some(warm_first_bar(
            &mut self.overlay,
            &desktop,
            self.mode,
            &self.known_apps,
            &self.settings,
        ));
    }

    pub fn on_app_icons(&mut self) {
        on_app_icons(self);
    }
}
