//! Extracts small application icons off the hotkey critical path into premultiplied BGRA.

use std::path::{Path, PathBuf};

use windows::core::HSTRING;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

#[derive(Clone, Debug)]
pub struct AppIcon {
    pub exe_name: String,
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

pub fn extract_icons(targets: Vec<(String, PathBuf)>) -> Vec<AppIcon> {
    // SAFETY: COM init/uninit paired cleanly on this worker thread.
    let com_ok = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok();
    let icons = targets
        .into_iter()
        .filter_map(|(exe, path)| extract_one(&exe, &path))
        .collect();
    if com_ok {
        // SAFETY: paired with successful CoInitializeEx above.
        unsafe { CoUninitialize() };
    }
    icons
}

fn extract_one(exe_name: &str, path: &Path) -> Option<AppIcon> {
    let wpath = HSTRING::from(path.as_os_str());
    let mut shfi = SHFILEINFOW::default();
    // SAFETY: valid path HSTRING and zeroed SHFILEINFOW; HICON destroyed below.
    let ok = unsafe {
        SHGetFileInfoW(
            &wpath,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut shfi),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_SMALLICON,
        )
    };
    if ok == 0 || shfi.hIcon.is_invalid() {
        return None;
    }
    let out = hicon_to_bgra(shfi.hIcon).map(|(width, height, bgra)| AppIcon {
        exe_name: exe_name.to_string(),
        width,
        height,
        bgra,
    });
    // SAFETY: HICON returned by SHGetFileInfoW must be freed via DestroyIcon.
    let _ = unsafe { DestroyIcon(shfi.hIcon) };
    out
}

fn hicon_to_bgra(
    hicon: windows::Win32::UI::WindowsAndMessaging::HICON,
) -> Option<(u32, u32, Vec<u8>)> {
    // SAFETY: queries HICON bitmaps and copies pixels with live GDI handles freed before return.
    unsafe {
        let mut ii = ICONINFO::default();
        if GetIconInfo(hicon, &mut ii).is_err() {
            return None;
        }
        let target_bmp = if !ii.hbmColor.is_invalid() {
            ii.hbmColor
        } else {
            ii.hbmMask
        };
        let mut bm = BITMAP::default();
        let got = GetObjectW(
            target_bmp.into(),
            size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut BITMAP as *mut _),
        );
        if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
            if !ii.hbmColor.is_invalid() {
                let _ = DeleteObject(ii.hbmColor.into());
            }
            if !ii.hbmMask.is_invalid() {
                let _ = DeleteObject(ii.hbmMask.into());
            }
            return None;
        }
        let (w, h) = (bm.bmWidth as u32, bm.bmHeight as u32);
        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let hdc = CreateCompatibleDC(None);
        let scan = if !hdc.is_invalid() {
            GetDIBits(
                hdc,
                target_bmp,
                0,
                h,
                Some(bgra.as_mut_ptr().cast()),
                &mut bmi,
                DIB_RGB_COLORS,
            )
        } else {
            0
        };
        if !hdc.is_invalid() {
            let _ = DeleteDC(hdc);
        }
        if !ii.hbmColor.is_invalid() {
            let _ = DeleteObject(ii.hbmColor.into());
        }
        if !ii.hbmMask.is_invalid() {
            let _ = DeleteObject(ii.hbmMask.into());
        }
        if scan == 0 {
            return None;
        }
        premultiply(&mut bgra);
        Some((w, h, bgra))
    }
}

fn premultiply(bgra: &mut [u8]) {
    let any_alpha = bgra.chunks_exact(4).any(|p| p[3] != 0);
    for px in bgra.chunks_exact_mut(4) {
        if !any_alpha {
            if px[0] != 0 || px[1] != 0 || px[2] != 0 {
                px[3] = 255;
            }
        } else {
            let a = px[3] as u16;
            px[0] = ((px[0] as u16 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u16 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u16 * a + 127) / 255) as u8;
        }
    }
}
