//! Shows a file in Explorer with the file selected. Runs on its own short-lived thread so the
//! UI thread (and the hotkey) never waits for the shell.

use std::path::{Path, PathBuf};

use windows::core::{w, HSTRING};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    ILCreateFromPathW, ILFree, SHOpenFolderAndSelectItems, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Opens an `https://` URL in the user's default browser without blocking the UI thread.
pub fn open_https_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    let url = url.to_string();
    let _ = std::thread::Builder::new()
        .name("snaprkaps-open-url".into())
        .spawn(move || {
            let wide = HSTRING::from(url);
            // SAFETY: passing static "open" verb and validated https:// URL to ShellExecuteW.
            unsafe {
                ShellExecuteW(None, w!("open"), &wide, None, None, SW_SHOWNORMAL);
            }
        });
}

pub fn in_explorer(path: &Path) {
    let path: PathBuf = path.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("snaprkaps-reveal".into())
        .spawn(move || {
            let p = HSTRING::from(path.as_os_str());
            // SAFETY: COM is set up and torn down on this thread; the item list from
            // ILCreateFromPathW is checked for null and freed after use.
            unsafe {
                let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
                let pidl = ILCreateFromPathW(&p);
                if !pidl.is_null() {
                    let _ = SHOpenFolderAndSelectItems(pidl, None, 0);
                    ILFree(Some(pidl));
                }
                if init {
                    CoUninitialize();
                }
            }
        });
}
