//! Writing a file so that a failure never leaves a partial file under the real name.

use std::fs::OpenOptions;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// A hidden temporary name next to `path`.
fn temp_name(path: &Path) -> PathBuf {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

/// Writes `bytes` to a temporary file next to `path` and then moves it to `path`. With
/// `replace` false an existing `path` is never touched: the result is `AlreadyExists`.
/// On any error the temporary file is removed.
pub fn write_atomic(path: &Path, bytes: &[u8], replace: bool) -> io::Result<()> {
    let tmp = temp_name(path);
    let result = (|| {
        let mut f = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        if replace {
            return std::fs::rename(&tmp, path);
        }
        // A hard link claims the name only if it is free; then the temporary name goes.
        match std::fs::hard_link(&tmp, path) {
            Ok(()) => {
                let _ = std::fs::remove_file(&tmp);
                Ok(())
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => Err(e),
            // No hard links on this drive (FAT, exFAT): reserve the name, then replace it.
            Err(_) => {
                OpenOptions::new().write(true).create_new(true).open(path)?;
                std::fs::rename(&tmp, path)
            }
        }
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("snaprkaps-files-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("temp dir");
        d
    }

    fn leftovers(d: &Path) -> Vec<String> {
        std::fs::read_dir(d)
            .expect("dir")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with(".tmp"))
            .collect()
    }

    #[test]
    fn writes_and_replaces_when_asked() {
        let d = dir("replace");
        let p = d.join("a.png");
        write_atomic(&p, b"one", true).expect("write");
        write_atomic(&p, b"two", true).expect("replace");
        assert_eq!(std::fs::read(&p).expect("read"), b"two");
        assert!(leftovers(&d).is_empty());
    }

    #[test]
    fn never_overwrites_without_replace() {
        let d = dir("keep");
        let p = d.join("a.png");
        write_atomic(&p, b"first", false).expect("write");
        let e = write_atomic(&p, b"second", false).expect_err("exists");
        assert_eq!(e.kind(), ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&p).expect("read"), b"first");
        assert!(leftovers(&d).is_empty());
    }

    #[test]
    fn a_failed_write_leaves_nothing() {
        let d = dir("fail");
        let p = d.join("missing-folder").join("a.png");
        assert!(write_atomic(&p, b"x", true).is_err());
        assert!(!p.exists());
        assert!(leftovers(&d).is_empty());
    }
}
