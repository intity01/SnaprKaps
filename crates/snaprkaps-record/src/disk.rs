//! Free disk space checks for the recording folder.

use std::path::Path;

use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_core::HSTRING;

/// Below this much free space recording does not start.
pub const MIN_FREE_TO_START: u64 = 500 * 1024 * 1024;
/// Below this much free space a running recording stops and saves.
pub const MIN_FREE_WHILE_RECORDING: u64 = 200 * 1024 * 1024;

/// Free bytes available to this user on the drive holding `dir` (or its nearest existing
/// parent, since the recordings folder may not exist yet). `None` if Windows cannot tell.
pub fn free_disk_bytes(dir: &Path) -> Option<u64> {
    let existing = dir.ancestors().find(|p| p.exists())?;
    let wide = HSTRING::from(existing.as_os_str());
    let mut free = 0u64;
    // SAFETY: `wide` is a valid NUL-terminated path and `free` outlives the call.
    unsafe { GetDiskFreeSpaceExW(&wide, Some(&mut free), None, None) }.ok()?;
    Some(free)
}

/// True if `free` bytes (unknown counts as enough) are too few to start recording.
pub fn too_little_to_start(free: Option<u64>) -> bool {
    free.is_some_and(|f| f < MIN_FREE_TO_START)
}

/// True if `free` bytes (unknown counts as enough) mean a running recording must stop.
pub fn must_stop_recording(free: Option<u64>) -> bool {
    free.is_some_and(|f| f < MIN_FREE_WHILE_RECORDING)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_and_unknown_space() {
        let mb = 1024 * 1024;
        assert!(too_little_to_start(Some(499 * mb)));
        assert!(!too_little_to_start(Some(500 * mb)));
        assert!(!too_little_to_start(None));
        assert!(must_stop_recording(Some(199 * mb)));
        assert!(!must_stop_recording(Some(200 * mb)));
        assert!(!must_stop_recording(None));
    }

    #[test]
    fn reads_free_space_for_a_missing_subfolder() {
        let dir = std::env::temp_dir()
            .join("snaprkaps-no-such-folder")
            .join("deeper");
        assert!(free_disk_bytes(&dir).is_some_and(|f| f > 0));
    }
}
