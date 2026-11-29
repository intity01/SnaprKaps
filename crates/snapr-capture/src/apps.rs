//! Open desktop applications and pickable top-level windows in z-order.

use std::path::{Path, PathBuf};

use snapr_core::apps_list::AppWindow;
use snapr_core::Rect;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowLongPtrW, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
};
use windows_core::BOOL;

const SKIP_CLASSES: [&str; 3] = ["Progman", "WorkerW", "Shell_TrayWnd"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenApp {
    pub exe_name: String,
    pub exe_path: PathBuf,
    pub display_name: String,
    pub pid: u32,
    pub hwnd: isize,
    pub title: String,
    pub bounds: Rect,
    pub z_order: usize,
}

impl OpenApp {
    pub fn to_core_window(&self) -> AppWindow {
        AppWindow {
            hwnd: self.hwnd,
            exe_name: self.exe_name.clone(),
            display_name: self.display_name.clone(),
            title: self.title.clone(),
            z_order: self.z_order,
        }
    }
}

struct Walk {
    skip_pid: u32,
    out: Vec<OpenApp>,
}

/// Enumerates visible, non-minimised, non-cloaked, non-tool top-level windows in z-order.
pub fn open_apps(skip_pid: u32) -> Vec<OpenApp> {
    let mut walk = Walk {
        skip_pid,
        out: Vec::new(),
    };
    // SAFETY: callback runs synchronously inside EnumWindows while `walk` is live.
    unsafe {
        let _ = EnumWindows(Some(on_window), LPARAM(&mut walk as *mut Walk as isize));
    }
    walk.out
}

pub fn open_app_windows(skip_pid: u32) -> (Vec<OpenApp>, Vec<AppWindow>) {
    let apps = open_apps(skip_pid);
    let wins = apps.iter().map(OpenApp::to_core_window).collect();
    (apps, wins)
}

pub fn sort_apps(apps: &mut [OpenApp]) {
    apps.sort_by(|a, b| {
        a.display_name
            .to_ascii_lowercase()
            .cmp(&b.display_name.to_ascii_lowercase())
            .then_with(|| a.title.cmp(&b.title))
    });
}

pub fn display_name_from_exe(exe: &str) -> String {
    let stem = Path::new(exe)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(exe);
    let mut out = String::with_capacity(stem.len());
    let mut cap = true;
    for ch in stem.chars() {
        if ch == '-' || ch == '_' || ch == '.' {
            out.push(' ');
            cap = true;
        } else if cap {
            out.extend(ch.to_uppercase());
            cap = false;
        } else {
            out.push(ch);
        }
    }
    if out.is_empty() {
        exe.to_string()
    } else {
        out
    }
}

unsafe extern "system" fn on_window(hwnd: HWND, data: LPARAM) -> BOOL {
    // SAFETY: `data` points to `Walk` allocated on `open_apps`'s stack for this call.
    let walk = unsafe { &mut *(data.0 as *mut Walk) };
    let z = walk.out.len();
    if let Some(app) = inspect_window(hwnd, walk.skip_pid, z) {
        walk.out.push(app);
    }
    true.into()
}

fn inspect_window(hwnd: HWND, skip_pid: u32, z_order: usize) -> Option<OpenApp> {
    // SAFETY: `hwnd` is a window handle yielded by EnumWindows; buffers are stack locals.
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return None;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if ex & (WS_EX_TRANSPARENT.0 | WS_EX_TOOLWINDOW.0) != 0 {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == skip_pid {
            return None;
        }
        let mut cloaked = 0u32;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut _,
            size_of::<u32>() as u32,
        );
        if cloaked != 0 {
            return None;
        }
        let mut class = [0u16; 32];
        let cn = GetClassNameW(hwnd, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..cn]);
        if SKIP_CLASSES.contains(&class.as_str()) {
            return None;
        }
        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return None;
        }
        let mut tbuf = vec![0u16; title_len as usize + 1];
        let tn = GetWindowTextW(hwnd, &mut tbuf).max(0) as usize;
        let title = String::from_utf16_lossy(&tbuf[..tn]).trim().to_string();
        if title.is_empty() {
            return None;
        }
        let mut r = RECT::default();
        let dwm = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            &mut r as *mut RECT as *mut _,
            size_of::<RECT>() as u32,
        );
        if dwm.is_err() && GetWindowRect(hwnd, &mut r).is_err() {
            return None;
        }
        if r.right <= r.left || r.bottom <= r.top {
            return None;
        }
        let (exe_name, exe_path) = process_exe_info(pid)?;
        Some(OpenApp {
            display_name: display_name_from_exe(&exe_name),
            exe_name,
            exe_path,
            pid,
            hwnd: hwnd.0 as isize,
            title,
            bounds: Rect::new(r.left, r.top, r.right, r.bottom),
            z_order,
        })
    }
}

fn process_exe_info(pid: u32) -> Option<(String, PathBuf)> {
    // SAFETY: opens process for limited query and closes handle unconditionally.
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
        let full = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
        let name = full
            .file_name()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())?;
        Some((name, full))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(exe: &str, name: &str, z: usize) -> OpenApp {
        OpenApp {
            exe_name: exe.into(),
            exe_path: PathBuf::from(exe),
            display_name: name.into(),
            pid: 1,
            hwnd: 10 + z as isize,
            title: "Win".into(),
            bounds: Rect::new(0, 0, 100, 100),
            z_order: z,
        }
    }

    #[test]
    fn display_name_and_z_order_conversion_work() {
        assert_eq!(display_name_from_exe("chrome.exe"), "Chrome");
        assert_eq!(display_name_from_exe("ms-teams.exe"), "Ms Teams");
        let a = sample("brave.exe", "Brave", 2);
        let cw = a.to_core_window();
        assert_eq!(cw.z_order, 2);
        assert_eq!(cw.exe_name, "brave.exe");
    }
}
