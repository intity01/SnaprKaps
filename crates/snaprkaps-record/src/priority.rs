//! Asks Windows to treat the recording thread as screen capture work, so a busy PC does not
//! make it miss frames.

use windows::core::w;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW,
};

/// While this lives, its thread runs ahead of ordinary work (the "Capture" class of Windows'
/// multimedia scheduler, which always leaves a share of the processor to everything else).
pub(crate) struct CapturePriority(Option<HANDLE>);

impl CapturePriority {
    /// Windows may refuse; recording then goes on at the usual priority.
    pub fn enter() -> Self {
        let mut task = 0u32;
        // SAFETY: a constant, null-terminated class name and a live out-parameter.
        let handle = unsafe { AvSetMmThreadCharacteristicsW(w!("Capture"), &mut task) };
        Self(handle.ok())
    }
}

impl Drop for CapturePriority {
    fn drop(&mut self) {
        if let Some(handle) = self.0.take() {
            // SAFETY: the handle came from `enter`, on this thread, and is given back once.
            let _ = unsafe { AvRevertMmThreadCharacteristics(handle) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CapturePriority;
    use windows::Win32::System::Threading::{GetCurrentThread, GetThreadPriority};

    #[test]
    fn capture_priority_is_given_and_can_be_taken_again() {
        for _ in 0..2 {
            let held = CapturePriority::enter();
            assert!(held.0.is_some(), "Windows knows the Capture class");
            drop(held);
        }
        // SAFETY: the pseudo-handle of this thread is always valid.
        assert_eq!(unsafe { GetThreadPriority(GetCurrentThread()) }, 0);
    }
}
