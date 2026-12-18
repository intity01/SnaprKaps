//! What a program calls itself ("Google Chrome", not `chrome.exe`), and where Windows has it
//! installed when no window of it is open. Reads files and the registry; writes nothing.

use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, SearchPathW, VerQueryValueW,
};
use windows::Win32::System::Registry::{
    RegGetValueW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ,
};

use crate::apps::display_name_from_exe;

/// Longer descriptions are a sentence, not a name.
const LONGEST: usize = 40;

/// The program's own name, or its file name tidied up when it has none.
pub fn app_name(path: &Path) -> String {
    description(path).unwrap_or_else(|| {
        let file = path.file_name().and_then(|n| n.to_str());
        display_name_from_exe(file.unwrap_or_default())
    })
}

/// The `FileDescription` in the program's version information.
fn description(path: &Path) -> Option<String> {
    let file = HSTRING::from(path.as_os_str());
    // SAFETY: a size query on a path that lives through the call.
    let size = unsafe { GetFileVersionInfoSizeW(&file, None) };
    if size == 0 {
        return None;
    }
    // u32s, so the block is aligned for the structures read from it.
    let mut block = vec![0u32; (size as usize).div_ceil(4)];
    // SAFETY: `block` has room for the `size` bytes asked for.
    unsafe { GetFileVersionInfoW(&file, None, size, block.as_mut_ptr().cast()) }.ok()?;

    let languages = entry(&block, w!(r"\VarFileInfo\Translation"), 1)?;
    languages.chunks_exact(4).find_map(|l| {
        let (language, codepage) = (
            u16::from_le_bytes([l[0], l[1]]),
            u16::from_le_bytes([l[2], l[3]]),
        );
        let key = format!(r"\StringFileInfo\{language:04x}{codepage:04x}\FileDescription");
        let text = entry(&block, PCWSTR(HSTRING::from(key).as_ptr()), 2)?;
        let wide: Vec<u16> = text
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|&c| c != 0)
            .collect();
        let name = String::from_utf16_lossy(&wide).trim().to_owned();
        (!name.is_empty() && name.chars().count() <= LONGEST).then_some(name)
    })
}

/// One value of a version block as bytes; its length is counted in `unit`s of that many bytes.
fn entry(block: &[u32], key: PCWSTR, unit: usize) -> Option<&[u8]> {
    let (mut at, mut len) = (std::ptr::null_mut::<c_void>(), 0u32);
    // SAFETY: `block` is a whole version block; `key` is a live null-terminated string.
    let found = unsafe { VerQueryValueW(block.as_ptr().cast(), key, &mut at, &mut len) };
    if !found.as_bool() || at.is_null() {
        return None;
    }
    let start = (at as usize).checked_sub(block.as_ptr() as usize)?;
    let end = start.checked_add(len as usize * unit)?;
    if end > std::mem::size_of_val(block) {
        return None;
    }
    // SAFETY: start..end was just checked to lie inside `block`, which the result borrows.
    Some(unsafe { std::slice::from_raw_parts(at.cast::<u8>(), end - start) })
}

/// Where `exe` (a bare file name) is installed: Windows' App Paths list, then its search path.
pub fn installed_path(exe: &str) -> Option<PathBuf> {
    // The name comes from settings.toml; only a plain file name may become part of a key.
    if exe.is_empty() || exe.contains(['\\', '/', ':']) {
        return None;
    }
    let key = HSTRING::from(format!(
        r"Software\Microsoft\Windows\CurrentVersion\App Paths\{exe}"
    ));
    let mut buf = [0u16; 1024];
    for root in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let mut bytes = std::mem::size_of_val(&buf) as u32;
        let (data, size) = (buf.as_mut_ptr().cast(), &mut bytes as *mut u32);
        // SAFETY: reads a string of at most `bytes` bytes into `buf`; all pointers are live.
        let read = unsafe {
            RegGetValueW(
                root,
                &key,
                None,
                RRF_RT_REG_SZ,
                None,
                Some(data),
                Some(size),
            )
        };
        if read == ERROR_SUCCESS {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let path = String::from_utf16_lossy(&buf[..len]);
            let path = PathBuf::from(path.trim().trim_matches('"'));
            if path.is_file() {
                return Some(path);
            }
        }
    }
    // SAFETY: `buf` is the output and its length is passed with it.
    let len = unsafe { SearchPathW(None, &HSTRING::from(exe), None, Some(&mut buf), None) };
    let found = buf.get(..len as usize).filter(|f| !f.is_empty())?;
    Some(PathBuf::from(String::from_utf16_lossy(found)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_name_is_the_programs_own_and_else_its_file_name() {
        let explorer = installed_path("explorer.exe").expect("Windows has it");
        assert!(explorer.is_file());
        let name = app_name(&explorer);
        assert!(
            !name.to_lowercase().contains(".exe") && name != "Explorer",
            "{name}"
        );
        assert_eq!(app_name(Path::new(r"C:\none\my-tool.exe")), "My Tool");
    }

    #[test]
    fn app_name_lookup_takes_plain_file_names_only() {
        for odd in ["", r"..\Run", "a/b.exe", "c:x.exe", "no-such-app-zz.exe"] {
            assert_eq!(installed_path(odd), None, "{odd}");
        }
    }
}
