//! Monitor work-area, DPI, DWM window bounds, and target badge helpers for recording overlays.

use std::path::Path;

use snaprkaps_capture::apps::display_name_from_exe;
use snaprkaps_core::Rect;
use snaprkaps_record::RecordTarget;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_TRANSPARENT,
};

/// Lets the mouse through our own window `hwnd` to what is below it, or stops it there.
pub(super) fn set_click_through(hwnd: HWND, through: bool) {
    let bit = WS_EX_TRANSPARENT.0 as isize;
    // SAFETY: toggling WS_EX_TRANSPARENT on our own window.
    unsafe {
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next = if through { ex | bit } else { ex & !bit };
        let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
        let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED;
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
    }
}

pub fn window_rect(hwnd_raw: isize) -> Option<Rect> {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    let mut r = RECT::default();
    // SAFETY: plain DWM / User32 rect query on target window.
    unsafe {
        let dwm = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size_of::<RECT>() as u32,
        );
        if dwm.is_err() && GetWindowRect(hwnd, &mut r).is_err() {
            return None;
        }
    }
    (r.right > r.left && r.bottom > r.top).then(|| Rect::new(r.left, r.top, r.right, r.bottom))
}

pub fn monitor_rect_for(r: Rect) -> Rect {
    let center = POINT {
        x: (r.left + r.right) / 2,
        y: (r.top + r.bottom) / 2,
    };
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: plain full monitor bounds query (`rcMonitor`).
    unsafe {
        let mon = MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
    }
    let m = mi.rcMonitor;
    Rect::new(m.left, m.top, m.right, m.bottom)
}

pub fn monitor_work_and_dpi(r: Rect) -> (Rect, u32) {
    let center = POINT {
        x: (r.left + r.right) / 2,
        y: (r.top + r.bottom) / 2,
    };
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: plain monitor work-area and DPI queries.
    unsafe {
        let mon = MonitorFromPoint(center, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    }
    let w = mi.rcWork;
    (Rect::new(w.left, w.top, w.right, w.bottom), dx.max(96))
}

pub fn work_area_for_hwnd(hwnd: HWND) -> Rect {
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: plain monitor work-area query for a live window.
    unsafe {
        let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
    }
    let w = mi.rcWork;
    Rect::new(w.left, w.top, w.right, w.bottom)
}

pub fn is_window_minimized(hwnd_raw: isize) -> bool {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    // SAFETY: plain IsIconic query on target window handle.
    unsafe { IsIconic(hwnd) }.as_bool()
}

pub fn window_display_name(hwnd_raw: isize) -> Option<String> {
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    let mut pid = 0u32;
    // SAFETY: querying owning process ID and executable path or window title for badge label.
    let raw_name = unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        process_app_name(pid).or_else(|| window_title_text(hwnd))
    }?;
    let trimmed = raw_name.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(truncate_chars(trimmed, 12))
}

unsafe fn process_app_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    // SAFETY: caller ensures valid process query scope; handle is always closed.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let path_str = String::from_utf16_lossy(&buf[..len as usize]);
        let exe = Path::new(&path_str).file_name()?.to_str()?;
        Some(display_name_from_exe(exe))
    }
}

unsafe fn window_title_text(hwnd: HWND) -> Option<String> {
    // SAFETY: querying title length and reading UTF-16 chars into owned Vec.
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return None;
        }
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
        let text = String::from_utf16_lossy(&buf[..n]);
        (!text.trim().is_empty()).then_some(text)
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (idx, ch) in s.chars().enumerate() {
        if idx == max_chars {
            out.push('…');
            return out;
        }
        out.push(ch);
    }
    out
}

pub fn format_target_label(
    target: RecordTarget,
    rect: Rect,
    thai: bool,
    monitor_idx: usize,
    monitor_count: usize,
    window_name: Option<&str>,
) -> String {
    match target {
        RecordTarget::Window { .. } => {
            let prefix = if thai {
                "หน้าต่าง"
            } else {
                "Window"
            };
            match window_name.map(str::trim).filter(|s| !s.is_empty()) {
                Some(name) => format!("{prefix} · {name}"),
                None => prefix.into(),
            }
        }
        RecordTarget::Region { monitor_rect, .. } => {
            let is_full = rect.left <= monitor_rect.left
                && rect.top <= monitor_rect.top
                && rect.right >= monitor_rect.right - 1
                && rect.bottom >= monitor_rect.bottom - 1;
            if is_full {
                if monitor_count > 1 {
                    if thai {
                        format!("จอ {monitor_idx}")
                    } else {
                        format!("Screen {monitor_idx}")
                    }
                } else if thai {
                    "เต็มจอ".into()
                } else {
                    "Full Screen".into()
                }
            } else {
                format!("{}×{}", rect.width(), rect.height())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_window_fullscreen_screen_n_and_region_labels() {
        let mon = Rect::from_size(0, 0, 1920, 1080);
        let win = RecordTarget::Window { hwnd: 42 };
        assert_eq!(
            format_target_label(win, mon, false, 1, 1, Some("Chrome")),
            "Window · Chrome"
        );
        assert_eq!(format_target_label(win, mon, true, 1, 1, None), "หน้าต่าง");

        let full = RecordTarget::Region {
            rect: mon,
            monitor_rect: mon,
            hmonitor: 1,
        };
        assert_eq!(
            format_target_label(full, mon, false, 1, 1, None),
            "Full Screen"
        );
        assert_eq!(format_target_label(full, mon, true, 1, 1, None), "เต็มจอ");
        assert_eq!(
            format_target_label(full, mon, false, 2, 2, None),
            "Screen 2"
        );
        assert_eq!(format_target_label(full, mon, true, 2, 2, None), "จอ 2");

        let custom = Rect::from_size(100, 100, 1280, 720);
        assert_eq!(
            format_target_label(full, custom, true, 1, 2, None),
            "1280×720"
        );
    }
}
