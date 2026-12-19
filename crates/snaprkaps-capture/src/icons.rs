//! Extracts small application icons off the hotkey critical path into premultiplied BGRA.

use std::path::{Path, PathBuf};

use windows::core::HSTRING;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::UI::Shell::ExtractIconExW;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

#[derive(Clone, Debug)]
pub struct AppIcon {
    pub exe_name: String,
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// Reads each program's own small icon from its executable. The shell's icon lookup is not
/// used: it loads thumbnail, URL and imaging libraries that stay in memory until SnaprKaps exits.
/// A program without an icon of its own is left out, and the bar shows its initial instead.
pub fn extract_icons(targets: Vec<(String, PathBuf)>) -> Vec<AppIcon> {
    targets
        .into_iter()
        .filter_map(|(exe, path)| extract_one(&exe, &path))
        .collect()
}

fn extract_one(exe_name: &str, path: &Path) -> Option<AppIcon> {
    let wpath = HSTRING::from(path.as_os_str());
    let mut icon = HICON::default();
    // SAFETY: valid path HSTRING and room for exactly the one icon asked for; destroyed below.
    let got = unsafe { ExtractIconExW(&wpath, 0, None, Some(&mut icon), 1) };
    if got == 0 || icon.is_invalid() {
        return None;
    }
    let out = hicon_to_bgra(icon).map(|(width, height, bgra)| AppIcon {
        exe_name: exe_name.to_string(),
        width,
        height,
        bgra,
    });
    // SAFETY: HICON returned by ExtractIconExW must be freed via DestroyIcon.
    let _ = unsafe { DestroyIcon(icon) };
    out
}

fn hicon_to_bgra(hicon: HICON) -> Option<(u32, u32, Vec<u8>)> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_icon_inside_a_windows_program() {
        let root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_default();
        let found = extract_icons(vec![
            ("explorer.exe".into(), root.join("explorer.exe")),
            ("missing.exe".into(), root.join("missing.exe")),
        ]);
        assert_eq!(found.len(), 1);
        let icon = &found[0];
        assert_eq!(icon.exe_name, "explorer.exe");
        assert!(icon.width >= 16 && icon.height >= 16);
        assert_eq!(icon.bgra.len(), (icon.width * icon.height * 4) as usize);
        assert!(icon.bgra.chunks_exact(4).any(|p| p[3] != 0));
    }
}
