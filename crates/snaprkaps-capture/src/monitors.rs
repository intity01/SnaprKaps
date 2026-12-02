//! Monitor enumeration in physical pixels.

use snaprkaps_core::{Desktop, Monitor, Rect};
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO,
};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::MONITORINFOF_PRIMARY;
use windows_core::BOOL;

/// A monitor plus the OS handle capture needs.
#[derive(Clone, Copy, Debug)]
pub struct MonitorHandle {
    pub handle: HMONITOR,
    pub info: Monitor,
}

/// Makes the process per-monitor DPI aware (v2), so every coordinate the OS hands us is in
/// physical pixels. Call once at startup, before creating any window. Fails harmlessly if the
/// manifest already set it.
pub fn enable_per_monitor_dpi() {
    // SAFETY: takes a constant context value; no pointers involved.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// The monitors attached right now. Call again after a display or DPI change.
pub fn current() -> (Desktop, Vec<MonitorHandle>) {
    let mut handles: Vec<MonitorHandle> = Vec::new();
    // SAFETY: the callback only runs during this call, and `handles` outlives it.
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(on_monitor),
            LPARAM(&mut handles as *mut Vec<MonitorHandle> as isize),
        );
    }
    handles.sort_by_key(|m| (!m.info.primary, m.info.rect.left, m.info.rect.top));
    let desktop = Desktop::new(handles.iter().map(|m| m.info).collect());
    (desktop, handles)
}

unsafe extern "system" fn on_monitor(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `data` is the `&mut Vec` passed by `current`, alive for the whole enumeration.
    let out = unsafe { &mut *(data.0 as *mut Vec<MonitorHandle>) };
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `mi` is a properly sized MONITORINFO.
    if !unsafe { GetMonitorInfoW(h, &mut mi) }.as_bool() {
        return true.into();
    }
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: both out-pointers are live locals.
    let _ = unsafe { GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) };
    let r = mi.rcMonitor;
    out.push(MonitorHandle {
        handle: h,
        info: Monitor {
            rect: Rect::new(r.left, r.top, r.right, r.bottom),
            dpi: dx.max(1),
            primary: mi.dwFlags & MONITORINFOF_PRIMARY != 0,
        },
    });
    true.into()
}
