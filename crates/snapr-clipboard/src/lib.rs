//! Putting an image on the Windows clipboard fast.
//!
//! The pixels are written once, straight from the GPU readback into the clipboard's own memory
//! block, as `CF_DIBV5` (bottom-up 32-bit BGRA with an sRGB colour space). Windows synthesises
//! `CF_DIB` and `CF_BITMAP` for older apps on demand, so we never encode anything else up front.

#![cfg(windows)]

use std::time::{Duration, Instant};

use snapr_core::dib::{dibv5_len, write_dibv5};
use snapr_core::image::BgraView;
use snapr_core::Rect;
use windows::Win32::Foundation::{GlobalFree, E_FAIL, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::Ole::CF_DIBV5;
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
