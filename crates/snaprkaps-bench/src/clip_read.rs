//! Reading the picture a capture left on the clipboard.

use std::time::Duration;

use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_BITFIELDS};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

use crate::watch::wait_until;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture {
    pub size: (i32, i32),
    /// The middle pixel as red, green, blue.
    pub centre: [u8; 3],
}

/// The middle pixel of a 24 or 32 bit device-independent bitmap.
fn centre_of(dib: &[u8], header: &BITMAPINFOHEADER) -> Option<[u8; 3]> {
    let (w, h) = (header.biWidth, header.biHeight.abs());
    let bytes = usize::from(header.biBitCount / 8);
    if w <= 0 || h <= 0 || !(3..=4).contains(&bytes) {
        return None;
    }
    // A plain header with bit fields is followed by three 32-bit masks.
    let masks = if header.biCompression == BI_BITFIELDS.0 && header.biSize == 40 {
        12
    } else {
        0
    };
    let stride = (w as usize * usize::from(header.biBitCount)).div_ceil(32) * 4;
    let at = header.biSize as usize + masks + stride * (h as usize / 2) + bytes * (w as usize / 2);
    let pixel = dib.get(at..at + 3)?;
    Some([pixel[2], pixel[1], pixel[0]])
}

/// The picture on the clipboard, if there is one.
pub fn picture() -> Option<Picture> {
    const CF_DIB: u32 = 8;
    // Another program may hold the clipboard for a moment after it changes.
    // SAFETY: opens, reads and closes the clipboard on this thread; the locked memory is a
    // DIB, which starts with a BITMAPINFOHEADER, and is only read while locked.
    unsafe {
        wait_until(Duration::from_millis(500), || OpenClipboard(None).is_ok())?;
        let found = GetClipboardData(CF_DIB).ok().and_then(|h| {
            let memory = HGLOBAL(h.0);
            let data = GlobalLock(memory) as *const u8;
            let len = GlobalSize(memory);
            let read = (!data.is_null() && len >= size_of::<BITMAPINFOHEADER>()).then(|| {
                let header = std::ptr::read_unaligned(data.cast::<BITMAPINFOHEADER>());
                let dib = std::slice::from_raw_parts(data, len);
                centre_of(dib, &header).map(|centre| Picture {
                    size: (header.biWidth, header.biHeight.abs()),
                    centre,
                })
            });
            let _ = GlobalUnlock(memory);
            read.flatten()
        });
        let _ = CloseClipboard();
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_pixel_is_read_in_red_green_blue_order() {
        let header = BITMAPINFOHEADER {
            biSize: 40,
            biWidth: 3,
            biHeight: 3,
            biBitCount: 32,
            ..Default::default()
        };
        let mut dib = vec![0u8; 40 + 3 * 3 * 4];
        dib[40 + 12 + 4..40 + 12 + 7].copy_from_slice(&[1, 2, 3]);
        assert_eq!(centre_of(&dib, &header), Some([3, 2, 1]));
        assert_eq!(centre_of(&dib[..50], &header), None);
    }
}
