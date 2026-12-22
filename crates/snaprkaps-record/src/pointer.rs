//! The mouse pointer in window recordings. Windows draws it into a window capture at a moment of
//! its own, so the pointer shook over a window being dragged. Here it is read together with the
//! window's place and drawn over the picture.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, GetObjectW,
    SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetCursorInfo, GetGUIThreadInfo, GetIconInfo, GetWindowThreadProcessId, CURSORINFO,
    CURSOR_SHOWING, DI_NORMAL, GUITHREADINFO, GUI_INMOVESIZE, HICON, ICONINFO,
};

/// Where the pointer is, in pixels from the window's top-left corner, and which one it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pointer {
    pub x: i32,
    pub y: i32,
    pub shape: isize,
    /// Its place on the screen.
    pub screen: (i32, i32),
}

/// A pointer's picture: premultiplied BGRA. A pixel with colour but no cover turns the picture
/// below it over, as the text pointer does on some screens.
pub(crate) struct Shot {
    pub shape: isize,
    pub width: u32,
    pub height: u32,
    pub hot_x: i32,
    pub hot_y: i32,
    pub bgra: Vec<u8>,
}

/// The pointer over `hwnd`, whose visible part is `width` x `height`; `None` when it is hidden or
/// outside the window.
pub(crate) fn pointer_over(hwnd: HWND, width: u32, height: u32) -> Option<Pointer> {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    let mut frame = RECT::default();
    // SAFETY: local out-structs of the sizes given; the pointer and the window are read one right
    // after the other, so a window dragged by its title keeps the pointer in the same place.
    unsafe {
        GetCursorInfo(&mut info).ok()?;
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut frame as *mut RECT).cast(),
            size_of::<RECT>() as u32,
        )
        .ok()?;
    }
    let (x, y) = (
        info.ptScreenPos.x - frame.left,
        info.ptScreenPos.y - frame.top,
    );
    let inside = (0..width as i32).contains(&x) && (0..height as i32).contains(&y);
    let showing = info.flags.0 & CURSOR_SHOWING.0 != 0 && !info.hCursor.is_invalid();
    (inside && showing).then_some(Pointer {
        x,
        y,
        shape: info.hCursor.0 as isize,
        screen: (info.ptScreenPos.x, info.ptScreenPos.y),
    })
}

/// `true` while `hwnd` is being moved or sized with the mouse.
pub(crate) fn moving(hwnd: HWND) -> bool {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: a local out-struct of the size given; a closed window gives thread 0.
    unsafe {
        let thread = GetWindowThreadProcessId(hwnd, None);
        thread != 0
            && GetGUIThreadInfo(thread, &mut info).is_ok()
            && info.flags.0 & GUI_INMOVESIZE.0 != 0
    }
}

/// The picture of pointer `shape`, drawn by Windows once on black and once on white: what differs
/// tells how much of the picture below shows through.
pub(crate) fn shoot(shape: isize) -> Option<Shot> {
    let icon = HICON(shape as *mut _);
    let mut info = ICONINFO::default();
    let mut bm = BITMAP::default();
    // SAFETY: a live pointer handle; both bitmaps GetIconInfo makes are freed before returning.
    unsafe {
        GetIconInfo(icon, &mut info).ok()?;
        let colour = !info.hbmColor.is_invalid();
        let sized = if colour { info.hbmColor } else { info.hbmMask };
        GetObjectW(
            sized.into(),
            size_of::<BITMAP>() as i32,
            Some((&mut bm as *mut BITMAP).cast()),
        );
        for bitmap in [info.hbmColor, info.hbmMask] {
            if !bitmap.is_invalid() {
                let _ = DeleteObject(bitmap.into());
            }
        }
        // A pointer without colour keeps its two masks one above the other.
        bm.bmHeight /= if colour { 1 } else { 2 };
    }
    let (width, height) = (
        u32::try_from(bm.bmWidth).ok()?,
        u32::try_from(bm.bmHeight).ok()?,
    );
    if width == 0 || height == 0 || width > 256 || height > 256 {
        return None;
    }
    let on_black = draw(icon, width, height, 0)?;
    let on_white = draw(icon, width, height, 255)?;
    Some(Shot {
        shape,
        width,
        height,
        hot_x: info.xHotspot as i32,
        hot_y: info.yHotspot as i32,
        bgra: cover(&on_black, &on_white),
    })
}

/// Draws `icon` over a `width` x `height` square of grey `under`, and returns its BGRA.
fn draw(icon: HICON, width: u32, height: u32, under: u8) -> Option<Vec<u8>> {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width as i32,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let len = width as usize * height as usize * 4;
    let mut bits = std::ptr::null_mut();
    // SAFETY: the section holds `len` bytes at `bits` while it lives; DC and bitmap are freed here.
    unsafe {
        let dc = CreateCompatibleDC(None);
        if dc.is_invalid() {
            return None;
        }
        let dib: Option<HBITMAP> =
            CreateDIBSection(Some(dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0).ok();
        let out = dib.filter(|_| !bits.is_null()).and_then(|dib| {
            let old = SelectObject(dc, dib.into());
            std::ptr::write_bytes(bits.cast::<u8>(), under, len);
            let drawn = DrawIconEx(
                dc,
                0,
                0,
                icon,
                width as i32,
                height as i32,
                0,
                None,
                DI_NORMAL,
            );
            let _ = GdiFlush();
            let pixels = std::slice::from_raw_parts(bits.cast::<u8>(), len).to_vec();
            SelectObject(dc, old);
            let _ = DeleteObject(dib.into());
            drawn.is_ok().then_some(pixels)
        });
        let _ = DeleteDC(dc);
        out
    }
}

/// Premultiplied BGRA from the same pointer drawn on black and on white.
pub(crate) fn cover(on_black: &[u8], on_white: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; on_black.len()];
    for ((o, b), w) in out
        .chunks_exact_mut(4)
        .zip(on_black.chunks_exact(4))
        .zip(on_white.chunks_exact(4))
    {
        let shows: i32 = (0..3)
            .map(|i| i32::from(w[i]) - i32::from(b[i]))
            .sum::<i32>()
            / 3;
        if shows < -64 {
            // Light on black and dark on white: it turns the picture over.
            o.copy_from_slice(&[255, 255, 255, 0]);
        } else {
            let a = (255 - shows).clamp(0, 255) as u8;
            o.copy_from_slice(&[b[0].min(a), b[1].min(a), b[2].min(a), a]);
        }
    }
    out
}

/// One colour channel of the pointer over the picture, the sum the graphics card makes too.
pub(crate) fn over(pointer: [u8; 4], below: u8, channel: usize) -> u8 {
    let c = f32::from(below) / 255.0;
    let (p, a) = (
        f32::from(pointer[channel]) / 255.0,
        f32::from(pointer[3]) / 255.0,
    );
    let turned = pointer[3] == 0 && pointer[..3] != [0, 0, 0];
    let out = if turned { 1.0 - c } else { p + c * (1.0 - a) };
    (out * 255.0 + 0.5) as u8
}

/// Draws `shot` over `bgra` (`width` x `height`) with its hot spot at (`x`, `y`), every side
/// times `scale`.
pub(crate) fn paint(
    bgra: &mut [u8],
    width: u32,
    height: u32,
    shot: &Shot,
    x: f64,
    y: f64,
    scale: f64,
) {
    if scale <= 0.0 || bgra.len() < width as usize * height as usize * 4 {
        return;
    }
    let left = (x - f64::from(shot.hot_x) * scale).round() as i64;
    let top = (y - f64::from(shot.hot_y) * scale).round() as i64;
    let w = (f64::from(shot.width) * scale).round().max(1.0) as i64;
    let h = (f64::from(shot.height) * scale).round().max(1.0) as i64;
    for dy in 0..h {
        let py = top + dy;
        if !(0..i64::from(height)).contains(&py) {
            continue;
        }
        let sy = ((dy as f64 / scale) as u32).min(shot.height - 1);
        for dx in 0..w {
            let px = left + dx;
            if !(0..i64::from(width)).contains(&px) {
                continue;
            }
            let sx = ((dx as f64 / scale) as u32).min(shot.width - 1);
            let s = ((sy * shot.width + sx) * 4) as usize;
            let p = [
                shot.bgra[s],
                shot.bgra[s + 1],
                shot.bgra[s + 2],
                shot.bgra[s + 3],
            ];
            if p == [0, 0, 0, 0] {
                continue;
            }
            let d = ((py * i64::from(width) + px) * 4) as usize;
            for c in 0..3 {
                bgra[d + c] = over(p, bgra[d + c], c);
            }
        }
    }
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
