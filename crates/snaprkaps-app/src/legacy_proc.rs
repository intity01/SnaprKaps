//! Finds and, when the user asks, ends copies of the old `snapr.exe` that are still running and
//! holding SnaprKaps's shortcuts. Nothing else is ever ended.

use snaprkaps_settings::legacy::is_legacy_exe;
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::ProcessStatus::EnumProcesses;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

use crate::applog;

/// Process ids whose image file is `snapr.exe`.
pub fn running() -> Vec<u32> {
    let mut ids = vec![0u32; 2048];
    let mut used = 0u32;
    let bytes = (ids.len() * size_of::<u32>()) as u32;
    // SAFETY: EnumProcesses fills at most `bytes` bytes of the live buffer and reports the count.
    if unsafe { EnumProcesses(ids.as_mut_ptr(), bytes, &mut used) }.is_err() {
        return Vec::new();
    }
    ids.truncate(used as usize / size_of::<u32>());
    ids.into_iter()
        .filter(|&pid| pid != 0 && image_path(pid).is_some_and(|p| is_legacy_exe(&p)))
        .collect()
}

/// Ends every running `snapr.exe`; returns how many were ended.
pub fn close_all() -> usize {
    let mut ended = 0;
    for pid in running() {
        // SAFETY: opens a process we just matched by image name for termination only; the
        // handle is closed right after.
        unsafe {
            let access =
                PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
            let Ok(h) = OpenProcess(access, false, pid) else {
                continue;
            };
            // Re-check under the open handle: the id could have been reused since the scan.
            let still_legacy = image_of(h).is_some_and(|p| is_legacy_exe(&p));
            if still_legacy && TerminateProcess(h, 0).is_ok() {
                // Its shortcuts are released only once it has really exited.
                let _ = WaitForSingleObject(h, 2000);
                ended += 1;
            }
            let _ = CloseHandle(h);
        }
    }
    applog::info(&format!(
        "ended {ended} old snapr.exe process(es) at the user's request"
    ));
    ended
}

fn image_path(pid: u32) -> Option<String> {
    // SAFETY: a limited query handle, closed before returning.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let path = image_of(h);
        let _ = CloseHandle(h);
        path
    }
}

fn image_of(h: HANDLE) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    // SAFETY: writes at most `len` UTF-16 units into the live buffer and updates `len`.
    unsafe {
        QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
            .ok()?;
    }
    Some(String::from_utf16_lossy(&buf[..len as usize]))
}
