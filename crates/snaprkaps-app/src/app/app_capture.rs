//! Async icon extraction and per-window WGC capture triggered by Mode Bar app buttons.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::time::Duration;

use snaprkaps_capture::apps::{self, OpenApp};
use snaprkaps_capture::icons::AppIcon;
use snaprkaps_capture::window_capture::{self, WindowCaptureError};
use snaprkaps_capture::{readback, Canvas, CaptureJob, Gpu};
use snaprkaps_core::apps_list::{self, AppGroup};
use snaprkaps_core::bar::BarLayout;
use snaprkaps_core::{CaptureMode, Cut, Desktop, Monitor, Point, Rect};
use snaprkaps_overlay::Overlay;
use snaprkaps_settings::Settings;
use std::time::Instant;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, PostMessageW};

use super::bar_flow::redraw_active;
use super::{trim_memory, App, CAPTURE_TIMEOUT};

/// Takes the kept graphics device out of `slot`, or makes a new one when there is none or Windows
/// has reset it.
pub(super) fn live_gpu(slot: &mut Option<Gpu>) -> windows_core::Result<Gpu> {
    match slot.take() {
        Some(g) if !g.is_lost() => Ok(g),
        _ => Gpu::new(),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn start_overlay_capture(
    #[cfg_attr(feature = "record-demo", allow(unused_variables))] owner: HWND,
    overlay: &mut Overlay,
    toast: &mut crate::toast::Toast,
    gpu: &mut Option<Gpu>,
    desktop: &Desktop,
    handles: &[snaprkaps_capture::monitors::MonitorHandle],
    layout: &BarLayout,
    animate: bool,
) -> windows_core::Result<(Instant, Option<CaptureJob>, Option<Canvas>)> {
    let active_gpu = live_gpu(gpu)?;
    if overlay.is_visible() {
        overlay.hide();
        overlay.reset();
    }
    overlay.set_solid(!crate::host::system_transparency());
    #[cfg(not(feature = "record-demo"))]
    {
        let shown = overlay.show(&active_gpu, desktop, Some(layout), animate);
        *gpu = Some(active_gpu.clone());
        shown?;
        let t_overlay = Instant::now();
        toast.hide();
        let wake = crate::host::frame_waker(owner);
        let job = CaptureJob::start(&active_gpu, desktop, handles, wake)?;
        Ok((t_overlay, Some(job), None))
    }
    #[cfg(feature = "record-demo")]
    {
        toast.hide();
        // SAFETY: waits one DWM composition cycle so hidden toast clears before capture.
        let _ = unsafe { windows::Win32::Graphics::Dwm::DwmFlush() };
        let captured =
            CaptureJob::start(&active_gpu, desktop, handles, || {})?.finish(CAPTURE_TIMEOUT)?;
        let shown = overlay
            .show(&active_gpu, desktop, Some(layout), animate)
            .and_then(|()| overlay.set_canvas(&captured));
        *gpu = Some(active_gpu);
        shown?;
        Ok((Instant::now(), None, Some(captured)))
    }
}

pub fn cancel_with_fade(app: &mut App) {
    crate::host::stop_watchdog(app.owner);
    let Some(s) = app.session.take() else {
        app.overlay.hide();
        app.overlay.reset();
        return;
    };
    if !s.bar_animate || !app.overlay.begin_fade_out() {
        app.overlay.hide();
        app.overlay.reset();
    }
    drop(s);
    trim_memory();
}

pub fn activate_demo_overlay(app: &mut App) {
    #[cfg(not(feature = "record-demo"))]
    crate::host::start_watchdog(app.owner, CAPTURE_TIMEOUT);
    #[cfg(feature = "record-demo")]
    {
        if app.takeover.is_some() {
            crate::win_keys::claim_foreground();
        }
        app.overlay.activate();
    }
}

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
                (record_mode, false),
                Default::default(),
                None,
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
    let layout = super::bar_view::build_layout(
        mon,
        count,
        mode,
        known,
        None,
        settings,
        (false, false),
        Default::default(),
        None,
    );
    let _ = overlay.warm_bar(&layout);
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

    let gpu = match live_gpu(&mut app.gpu) {
        Ok(g) => g,
        Err(e) => {
            notice(app, WindowCaptureError::Os(e.message()));
            return;
        }
    };

    let res = window_capture::capture_window(&gpu, hwnd, Duration::from_secs(1));
    match res {
        Ok(canvas) => {
            let whole = Rect::from_size(0, 0, canvas.width as i32, canvas.height as i32);
            let copied = readback::read_region(&gpu, &canvas, whole)
                .and_then(|mapped| app.put_on_clipboard(mapped, Cut::Rect));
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

#[cfg(test)]
#[path = "live_tests.rs"]
mod live_tests;
