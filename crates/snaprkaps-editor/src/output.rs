//! Ctrl+C (clipboard as CF_DIBV5 + PNG) and Ctrl+S (save dialog: PNG, JPG, PDF or WebP).

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use snaprkaps_annotate::formats::{self, Format};
use snaprkaps_annotate::{png, Image};
use snaprkaps_core::image::BgraView;
use snaprkaps_core::Rect;
use windows::core::{Result, HSTRING, PCWSTR, PWSTR};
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
    // The PNG keeps see-through parts; the bitmap, for apps that read no PNG, has white there.
    let white = (!img.is_opaque()).then(|| img.on_white());
    let (v, r) = view(white.as_ref().unwrap_or(img));
    snaprkaps_clipboard::copy_image_with_png(owner, v, r, &png).map_err(|e| e.message())
}

pub enum OcrOutcome {
    Copied,
    Empty,
}

/// Runs offline Windows OCR on `img` (already top-down BGRA) and copies non-empty text.
pub fn ocr(owner: HWND, img: &Image) -> std::result::Result<OcrOutcome, String> {
    let text = crate::ocr::recognize_bgra(img.width, img.height, &img.data)?;
    if text.is_empty() {
        return Ok(OcrOutcome::Empty);
    }
    snaprkaps_clipboard::copy_text(owner, &text).map_err(|e| e.message())?;
    Ok(OcrOutcome::Copied)
}

/// `snapr_YYYY-MM-DD_HH-MM-SS.png` in local time.
pub fn default_name(suffix: &str) -> String {
    // SAFETY: plain query.
    let t = unsafe { GetLocalTime() };
    format!(
        "SnaprKaps_{:04}-{:02}-{:02}_{:02}-{:02}-{:02}{suffix}.png",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

/// The file type chosen last, while SnaprKaps runs (an index into `Format::ALL`).
static LAST: AtomicUsize = AtomicUsize::new(0);

/// Asks where to save and in which type, then writes the file (never half-written).
/// `Ok(None)` when the user cancels.
pub fn save_dialog(owner: HWND, img: &Image) -> std::result::Result<Option<PathBuf>, String> {
    let Some((path, chosen)) = ask_path(owner).map_err(|e| e.message())? else {
        return Ok(None);
    };
    // A typed extension wins over the type list.
    let format = Format::from_path(&path).unwrap_or(chosen);
    if let Some(i) = Format::ALL.iter().position(|f| *f == format) {
        LAST.store(i, Ordering::Relaxed);
    }
    let bytes = formats::encode(img, format)?;
    snaprkaps_settings::write_atomic(&path, &bytes, true).map_err(|e| e.to_string())?;
    Ok(Some(path))
}

fn ask_path(owner: HWND) -> Result<Option<(PathBuf, Format)>> {
    // SAFETY: COM on this (UI) thread; repeated initialisation is harmless (S_FALSE).
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let names: Vec<(HSTRING, HSTRING)> = Format::ALL
        .iter()
        .map(|f| {
            (
                HSTRING::from(f.label()),
                HSTRING::from(format!("*.{}", f.ext())),
            )
        })
        .collect();
    let filters: Vec<COMDLG_FILTERSPEC> = names
        .iter()
        .map(|(n, s)| COMDLG_FILTERSPEC {
            pszName: PCWSTR(n.as_ptr()),
            pszSpec: PCWSTR(s.as_ptr()),
        })
        .collect();
    let last = LAST.load(Ordering::Relaxed).min(Format::ALL.len() - 1);
    let stem = default_name("");
    let stem = stem.trim_end_matches(".png");
    // SAFETY: creating the system save dialog and calling its methods with valid,
    // NUL-terminated strings (`names`, `stem`) that outlive each call.
    unsafe {
        let dlg: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
        dlg.SetFileTypes(&filters)?;
        dlg.SetFileTypeIndex(last as u32 + 1)?;
        dlg.SetDefaultExtension(&HSTRING::from(Format::ALL[last].ext()))?;
        dlg.SetFileName(&HSTRING::from(stem))?;
        if dlg.Show(Some(owner)).is_err() {
            return Ok(None); // cancelled
        }
        let index = dlg.GetFileTypeIndex().unwrap_or(1).max(1) as usize - 1;
        let chosen = Format::ALL[index.min(Format::ALL.len() - 1)];
        let item = dlg.GetResult()?;
        let p: PWSTR = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(p.to_string().unwrap_or_default());
        CoTaskMemFree(Some(p.0 as *const _));
        Ok(Some((path, chosen)))
    }
}
