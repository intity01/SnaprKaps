//! Putting an image on the Windows clipboard fast.
//!
//! The pixels are written once, straight from the GPU readback into the clipboard's own memory
//! block, as `CF_DIBV5` (bottom-up 32-bit BGRA with an sRGB colour space). Windows synthesises
//! `CF_DIB` and `CF_BITMAP` for older apps on demand, so we never encode anything else up front.

#![cfg(windows)]

use std::path::Path;
use std::time::{Duration, Instant};

use snaprkaps_core::dib::{dibv5_len, write_dibv5};
use snaprkaps_core::image::BgraView;
use snaprkaps_core::Rect;
use windows::Win32::Foundation::{GlobalFree, E_FAIL, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::DataExchange::{GetClipboardData, RegisterClipboardFormatW};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::{CF_DIBV5, CF_HDROP, CF_UNICODETEXT};
use windows::Win32::UI::Shell::DROPFILES;
use windows_core::{Error, Result};

/// How long to keep retrying when another app holds the clipboard open.
const OPEN_TIMEOUT: Duration = Duration::from_millis(250);

/// Replaces the clipboard contents with `region` of `src` (coordinates inside `src`).
/// `owner` becomes the clipboard owner; pass the app's main window.
pub fn copy_image(owner: HWND, src: BgraView<'_>, region: Rect) -> Result<()> {
    let len = dibv5_len(region.width() as u32, region.height() as u32);
    let block = Block::alloc(len)?;
    {
        let dst = block.lock()?;
        write_dibv5(src, region, dst.bytes).map_err(|e| Error::new(E_FAIL, format!("{e:?}")))?;
    }
    let _open = OpenGuard::open(owner)?;
    // SAFETY: the clipboard is open and owned by this thread.
    unsafe { EmptyClipboard()? };
    // SAFETY: `block` is an unlocked GMEM_MOVEABLE handle; on success the system owns it.
    unsafe { SetClipboardData(CF_DIBV5.0 as u32, Some(HANDLE(block.0 .0)))? };
    std::mem::forget(block);
    Ok(())
}

/// Like [`copy_image`], and also puts `png` (an encoded PNG of the same pixels) on the
/// clipboard as the registered "PNG" format, which browsers, Discord and Office prefer.
pub fn copy_image_with_png(owner: HWND, src: BgraView<'_>, region: Rect, png: &[u8]) -> Result<()> {
    let len = dibv5_len(region.width() as u32, region.height() as u32);
    let dib = Block::alloc(len)?;
    {
        let dst = dib.lock()?;
        write_dibv5(src, region, dst.bytes).map_err(|e| Error::new(E_FAIL, format!("{e:?}")))?;
    }
    let png_block = Block::alloc(png.len())?;
    png_block.lock()?.bytes.copy_from_slice(png);
    // SAFETY: plain call with a static, NUL-terminated name.
    let png_format = unsafe { RegisterClipboardFormatW(windows_core::w!("PNG")) };
    if png_format == 0 {
        return Err(Error::from_thread());
    }
    let _open = OpenGuard::open(owner)?;
    // SAFETY: the clipboard is open and owned by this thread.
    unsafe { EmptyClipboard()? };
    // SAFETY: both blocks are unlocked GMEM_MOVEABLE handles; on success the system owns them.
    unsafe { SetClipboardData(CF_DIBV5.0 as u32, Some(HANDLE(dib.0 .0)))? };
    std::mem::forget(dib);
    // SAFETY: as above.
    unsafe { SetClipboardData(png_format, Some(HANDLE(png_block.0 .0)))? };
    std::mem::forget(png_block);
    Ok(())
}

/// Puts plain text on the clipboard (CF_UNICODETEXT).
pub fn copy_text(owner: HWND, text: &str) -> Result<()> {
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let block = Block::alloc(wide.len() * 2)?;
    {
        let dst = block.lock()?;
        for (d, w) in dst.bytes.chunks_exact_mut(2).zip(&wide) {
            d.copy_from_slice(&w.to_le_bytes());
        }
    }
    let _open = OpenGuard::open(owner)?;
    // SAFETY: the clipboard is open and owned by this thread.
    unsafe { EmptyClipboard()? };
    // SAFETY: unlocked GMEM_MOVEABLE handle; on success the system owns it.
    unsafe { SetClipboardData(CF_UNICODETEXT.0 as u32, Some(HANDLE(block.0 .0)))? };
    std::mem::forget(block);
    Ok(())
}

/// Puts `path` on the clipboard as `CF_HDROP` so Explorer, chat apps and browsers can paste it.
pub fn copy_file(owner: HWND, path: &Path) -> Result<()> {
    let payload = build_dropfiles(path);
    let block = Block::alloc(payload.len())?;
    block.lock()?.bytes.copy_from_slice(&payload);
    let _open = OpenGuard::open(owner)?;
    // SAFETY: the clipboard is open and owned by this thread.
    unsafe { EmptyClipboard()? };
    // SAFETY: `block` is an unlocked GMEM_MOVEABLE handle; on success the system owns it.
    unsafe { SetClipboardData(CF_HDROP.0 as u32, Some(HANDLE(block.0 .0)))? };
    std::mem::forget(block);
    Ok(())
}

/// Builds a `DROPFILES` + double-NUL-terminated UTF-16LE file list payload.
fn build_dropfiles(path: &Path) -> Vec<u8> {
    let raw = path.to_string_lossy();
    let clean = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let header_len = size_of::<DROPFILES>();
    let wide: Vec<u16> = clean.encode_utf16().chain([0, 0]).collect();
    let mut out = Vec::with_capacity(header_len + wide.len() * 2);
    // DROPFILES layout: u32 pFiles, i32 pt.x, i32 pt.y, i32 fNC, i32 fWide (20 bytes).
    out.extend_from_slice(&(header_len as u32).to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&1i32.to_le_bytes());
    for unit in wide {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out
}

/// Reads plain text from the clipboard, if there is any.
pub fn read_text(owner: HWND) -> Option<String> {
    let _open = OpenGuard::open(owner).ok()?;
    // SAFETY: the clipboard is open; the handle stays owned by the clipboard.
    let h = unsafe { GetClipboardData(CF_UNICODETEXT.0 as u32) }.ok()?;
    let g = HGLOBAL(h.0);
    // SAFETY: CF_UNICODETEXT data is a global block holding a NUL-terminated UTF-16 string.
    let p = unsafe { GlobalLock(g) } as *const u16;
    if p.is_null() {
        return None;
    }
    let mut n = 0;
    // SAFETY: the block is NUL-terminated (format contract); we stop at the first NUL.
    while unsafe { *p.add(n) } != 0 {
        n += 1;
    }
    // SAFETY: `n` u16 values were just read from the locked block.
    let text = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n) });
    // SAFETY: balances the GlobalLock above.
    let _ = unsafe { GlobalUnlock(g) };
    Some(text)
}

/// A movable global memory block, freed on drop unless handed to the clipboard.
struct Block(HGLOBAL, usize);

impl Block {
    fn alloc(len: usize) -> Result<Self> {
        // SAFETY: plain allocation call.
        Ok(Self(unsafe { GlobalAlloc(GMEM_MOVEABLE, len)? }, len))
    }

    fn lock(&self) -> Result<Locked<'_>> {
        // SAFETY: `self.0` is a live movable block of `self.1` bytes.
        let p = unsafe { GlobalLock(self.0) } as *mut u8;
        if p.is_null() {
            return Err(Error::from_thread());
        }
        // SAFETY: GlobalLock returned a pointer to `self.1` writable bytes, valid until unlock,
        // which `Locked` performs before the block can be used again.
        let bytes = unsafe { std::slice::from_raw_parts_mut(p, self.1) };
        Ok(Locked { block: self, bytes })
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        // SAFETY: the block is ours (not given to the clipboard) and unlocked.
        let _ = unsafe { GlobalFree(Some(self.0)) };
    }
}

struct Locked<'a> {
    block: &'a Block,
    bytes: &'a mut [u8],
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        // SAFETY: balances the GlobalLock in `Block::lock`.
        let _ = unsafe { GlobalUnlock(self.block.0) };
    }
}

/// Holds the clipboard open; closes it on drop, even on error paths.
struct OpenGuard;

impl OpenGuard {
    fn open(owner: HWND) -> Result<Self> {
        let deadline = Instant::now() + OPEN_TIMEOUT;
        loop {
            // SAFETY: `owner` is a window of this thread (or null).
            match unsafe { OpenClipboard(Some(owner)) } {
                Ok(()) => return Ok(Self),
                Err(e) if Instant::now() >= deadline => return Err(e),
                Err(_) => std::thread::yield_now(),
            }
        }
    }
}

impl Drop for OpenGuard {
    fn drop(&mut self) {
        // SAFETY: the clipboard was opened by `OpenGuard::open` on this thread.
        let _ = unsafe { CloseClipboard() };
    }
}

#[cfg(test)]
mod tests {
    use super::build_dropfiles;
    use std::path::Path;
    use windows::Win32::UI::Shell::DROPFILES;

    #[test]
    fn dropfiles_header_and_double_nul_utf16_are_valid() {
        let bytes = build_dropfiles(Path::new(r"\\?\C:\Users\Demo\clip.mp4"));
        let p_files = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        assert_eq!(p_files as usize, size_of::<DROPFILES>());
        let f_wide = u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        assert_eq!(f_wide, 1);
        let utf16: Vec<u16> = bytes[p_files as usize..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert!(utf16.ends_with(&[0, 0]));
        let text = String::from_utf16_lossy(&utf16[..utf16.len() - 2]);
        assert_eq!(text, r"C:\Users\Demo\clip.mp4");
    }
}
