//! System Open / Folder dialogs for Settings & Setup (Windows IFileOpenDialog).

use std::path::PathBuf;

use windows::core::{Result, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST,
    FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
};

pub fn pick_folder(owner: HWND, title: &str) -> Option<PathBuf> {
    run_open(owner, title, FOS_PICKFOLDERS, &[]).ok().flatten()
}

pub fn pick_exe(owner: HWND, title: &str) -> Option<PathBuf> {
    run_open(
        owner,
        title,
        FOS_FILEMUSTEXIST,
        &[(crate::place::pick("โปรแกรม", "Programs"), "*.exe")],
    )
    .ok()
    .flatten()
}

pub fn pick_image(owner: HWND, title: &str) -> Option<PathBuf> {
    run_open(
        owner,
        title,
        FOS_FILEMUSTEXIST,
        &[(
            crate::place::pick("รูปภาพ", "Images"),
            "*.png;*.jpg;*.jpeg;*.webp",
        )],
    )
    .ok()
    .flatten()
}

fn run_open(
    owner: HWND,
    title: &str,
    extra_opts: windows::Win32::UI::Shell::FILEOPENDIALOGOPTIONS,
    filters: &[(&str, &str)],
) -> Result<Option<PathBuf>> {
    // SAFETY: COM initialisation on the editor UI thread; S_FALSE when already initialised.
    let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    let owned: Vec<(HSTRING, HSTRING)> = filters
        .iter()
        .map(|(n, s)| (HSTRING::from(*n), HSTRING::from(*s)))
        .collect();
    let specs: Vec<COMDLG_FILTERSPEC> = owned
        .iter()
        .map(|(n, s)| COMDLG_FILTERSPEC {
            pszName: PCWSTR(n.as_ptr()),
            pszSpec: PCWSTR(s.as_ptr()),
        })
        .collect();

    // SAFETY: `dlg` and HSTRING buffers stay alive across every COM method call; CoTaskMemFree
    // frees the PWSTR allocated by GetResult()->GetDisplayName.
    unsafe {
        let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        let cur = dlg.GetOptions()?;
        dlg.SetOptions(cur | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | extra_opts)?;
        dlg.SetTitle(&HSTRING::from(title))?;
        if !specs.is_empty() {
            dlg.SetFileTypes(&specs)?;
        }
        if dlg.Show(Some(owner)).is_err() {
            return Ok(None);
        }
        let item = dlg.GetResult()?;
        let raw: PWSTR = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let len = (0..).take_while(|&i| *raw.0.add(i) != 0).count();
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(raw.0, len));
        CoTaskMemFree(Some(raw.0 as *const _));
        Ok(Some(PathBuf::from(text)))
    }
}
