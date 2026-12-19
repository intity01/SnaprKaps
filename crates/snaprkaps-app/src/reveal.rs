//! Shows a file in Explorer with the file selected. Runs on its own short-lived thread so the
//! UI thread (and the hotkey) never waits for the shell.

use std::path::{Path, PathBuf};

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    ILCreateFromPathW, ILFree, SHFileOperationW, SHOpenFolderAndSelectItems, ShellExecuteW,
    FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW,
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

/// Opens a local file or folder with its default Windows application on a background thread.
pub fn open_path(path: &Path) {
    let path: PathBuf = path.to_path_buf();
    let _ = std::thread::Builder::new()
        .name("snaprkaps-open-path".into())
        .spawn(move || {
            let wide = HSTRING::from(path.as_os_str());
            // SAFETY: passing static "open" verb and existing path string to ShellExecuteW.
            unsafe {
                ShellExecuteW(None, w!("open"), &wide, None, None, SW_SHOWNORMAL);
            }
        });
}

/// Moves `path` to the Windows Recycle Bin (`FOF_ALLOWUNDO`), refusing any path outside `folder`.
pub fn trash_file_in(folder: &Path, path: &Path) -> Result<(), String> {
    let canon_folder = std::fs::canonicalize(folder).map_err(|e| e.to_string())?;
    let canon_path = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
    if !canon_path.starts_with(&canon_folder) || canon_path == canon_folder {
        return Err("Refusing to move a file outside the capture folder".into());
    }
    if !canon_path.is_file() {
        return Err("Only files can be moved to the Recycle Bin".into());
    }
    let raw = canon_path.to_string_lossy();
    let clean = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let from: Vec<u16> = clean.encode_utf16().chain([0, 0]).collect();
    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(from.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    // SAFETY: `from` stays alive and double-NUL-terminated for the entire SHFileOperationW call.
    let rc = unsafe { SHFileOperationW(&mut op) };
    if rc == 0 && !op.fAnyOperationsAborted.as_bool() {
        Ok(())
    } else {
        Err(format!("Could not move file to Recycle Bin (code {rc})"))
    }
}

#[cfg(test)]
mod tests {
    use super::trash_file_in;

    #[test]
    fn refuses_files_outside_capture_folder() {
        let root = std::env::temp_dir().join("snaprkaps-trash-scope-test");
        let _ = std::fs::remove_dir_all(&root);
        let sub = root.join("captures");
        std::fs::create_dir_all(&sub).expect("create sub");
        let outside = root.join("secret.txt");
        std::fs::write(&outside, b"keep").expect("write outside");
        assert!(trash_file_in(&sub, &outside).is_err());
        assert!(trash_file_in(&sub, &sub).is_err());
        assert!(outside.is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
