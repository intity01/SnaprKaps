//! Async icon extraction and per-window WGC capture triggered by Mode Bar app buttons.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::time::Duration;

use snapr_capture::apps::OpenApp;
use snapr_capture::icons::AppIcon;
use snapr_capture::{readback, window_capture, Gpu};
use snapr_core::apps_list::AppGroup;
use snapr_core::bar::BarLayout;
use snapr_core::{CaptureMode, Desktop, Monitor, Point, Rect};
use snapr_overlay::Overlay;
use snapr_settings::Settings;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, PostMessageW};

use super::bar_flow::redraw_active;
use super::{trim_memory, App};
use crate::pixels::to_image;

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

pub fn ensure_initial_bar<'a>(
    cache: &'a mut Option<(Monitor, usize, CaptureMode, BarLayout)>,
    mon: Monitor,
    monitor_count: usize,
    mode: CaptureMode,
    settings: &Settings,
) -> &'a BarLayout {
    let hit = cache
        .as_ref()
        .is_some_and(|(m, n, md, _)| *m == mon && *n == monitor_count && *md == mode);
    if !hit {
        *cache = None;
    }
    &cache
        .get_or_insert_with(|| {
            let layout =
                super::bar_view::build_layout(mon, monitor_count, mode, &[], None, settings);
            (mon, monitor_count, mode, layout)
        })
        .3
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
        .name("snapr-icons".into())
        .spawn(move || {
            let icons = snapr_capture::icons::extract_icons(targets);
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
                crate::host::warn(&format!("Capture failed: {e}"));
                return;
            }
        },
    };

    let res = window_capture::capture_window(&gpu, hwnd, Duration::from_secs(1));
    match res {
        Ok(canvas) => {
            let whole = Rect::from_size(0, 0, canvas.width as i32, canvas.height as i32);
            match readback::read_region(&gpu, &canvas, whole).and_then(|m| {
                let view = m.view();
                snapr_clipboard::copy_image(app.owner, view, whole)?;
                Ok(m)
            }) {
                Ok(mapped) => {
                    if let Some(img) = to_image(&mapped) {
                        if let Some(saver) = &app.saver {
                            saver.save(img.clone(), snapr_editor::default_name(""));
                        }
                        app.last_region = None;
                        app.last_image = Some(img.clone());
                        let mut at = POINT::default();
                        // SAFETY: plain query with a valid out pointer.
                        let _ = unsafe { GetCursorPos(&mut at) };
                        app.toast.show(img, at);
                    }
                }
                Err(e) => crate::host::warn(&format!("Could not copy the window: {e}")),
            }
        }
        Err(err) => {
            let thai = crate::host::thai_ui();
            let mut at = POINT::default();
            // SAFETY: plain query with a valid out pointer.
            let _ = unsafe { GetCursorPos(&mut at) };
            app.toast
                .show_notice(err.title(thai), err.message(thai), at);
        }
    }
    app.gpu = Some(gpu);
    trim_memory();
}
