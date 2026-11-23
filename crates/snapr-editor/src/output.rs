//! Ctrl+C (clipboard as CF_DIBV5 + PNG) and Ctrl+S (save dialog, PNG file).

use std::path::PathBuf;

use snapr_annotate::{png, Image};
use snapr_core::image::BgraView;
use snapr_core::Rect;
use windows::core::{w, Result, HSTRING, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{FileSaveDialog, IFileSaveDialog, SIGDN_FILESYSPATH};

fn view(img: &Image) -> (BgraView<'_>, Rect) {
    let v = BgraView {
        data: &img.data,
        width: img.width,
        height: img.height,
        stride: img.width as usize * 4,
    };
    (
        v,
        Rect::from_size(0, 0, img.width as i32, img.height as i32),
    )
}

pub fn copy(owner: HWND, img: &Image) -> std::result::Result<(), String> {
    let png = png::encode(img).map_err(|e| e.to_string())?;
    let (v, r) = view(img);
    snapr_clipboard::copy_image_with_png(owner, v, r, &png).map_err(|e| e.message())
}

/// `snapr_YYYY-MM-DD_HH-MM-SS.png` in local time.
pub fn default_name(suffix: &str) -> String {
    // SAFETY: plain query.
    let t = unsafe { GetLocalTime() };
    format!(
        "snapr_{:04}-{:02}-{:02}_{:02}-{:02}-{:02}{suffix}.png",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

/// Asks where to save, then writes the PNG. `Ok(None)` when the user cancels.
pub fn save_dialog(owner: HWND, img: &Image) -> std::result::Result<Option<PathBuf>, String> {
    let Some(path) = ask_path(owner).map_err(|e| e.message())? else {
        return Ok(None);
    };
    let png = png::encode(img).map_err(|e| e.to_string())?;
    std::fs::write(&path, png).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

fn ask_path(owner: HWND) -> Result<Option<PathBuf>> {
    // SAFETY: COM on this (UI) thread; repeated initialisation is harmless (S_FALSE).
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    // SAFETY: creating the system save dialog and calling its methods with valid,
    // NUL-terminated strings that outlive each call.
    unsafe {
        let dlg: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
        let filters = [COMDLG_FILTERSPEC {
            pszName: w!("PNG image"),
            pszSpec: w!("*.png"),
        }];
        dlg.SetFileTypes(&filters)?;
        dlg.SetDefaultExtension(w!("png"))?;
        dlg.SetFileName(&HSTRING::from(default_name("")))?;
        if dlg.Show(Some(owner)).is_err() {
            return Ok(None); // cancelled
        }
        let item = dlg.GetResult()?;
        let p: PWSTR = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(p.to_string().unwrap_or_default());
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(Some(path))
    }
}
