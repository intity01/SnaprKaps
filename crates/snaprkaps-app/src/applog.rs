//! The local log: `%LOCALAPPDATA%\SnaprKaps\logs\snaprkaps.log`, three files of at most 1 MB.
//!
//! Lines go to a background thread, so writing never blocks the message loop. Only short event
//! text is logged: never pixels, clipboard contents or text the user typed. Nothing leaves the PC.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;

use snaprkaps_settings::log_policy::{clean_line, file_names, needs_rotation};
use windows::Win32::System::SystemInformation::GetLocalTime;

static SINK: OnceLock<Sender<String>> = OnceLock::new();
static DIR: OnceLock<PathBuf> = OnceLock::new();

/// Starts the writer thread and the panic hook. Safe to call once; later calls do nothing.
pub fn init(dir: Option<PathBuf>) {
    let Some(dir) = dir else { return };
    if DIR.set(dir.clone()).is_err() {
        return;
    }
    let (tx, rx) = mpsc::channel::<String>();
    let spawned = std::thread::Builder::new()
        .name("snaprkaps-log".into())
        .spawn(move || {
            let _ = fs::create_dir_all(&dir);
            for line in rx {
                append(&dir, &line);
            }
        });
    if spawned.is_ok() {
        let _ = SINK.set(tx);
        install_panic_hook();
    }
}

pub fn info(text: &str) {
    send("INFO", text);
}

pub fn warn(text: &str) {
    send("WARN", text);
}

pub fn error(text: &str) {
    send("ERROR", text);
}

fn send(level: &str, text: &str) {
    if let Some(tx) = SINK.get() {
        let _ = tx.send(format_line(level, text));
    }
}

fn format_line(level: &str, text: &str) -> String {
    let home = std::env::var("USERPROFILE").ok();
    format!(
        "{} {level:5} {}\n",
        now(),
        clean_line(text, home.as_deref())
    )
}

fn now() -> String {
    // SAFETY: plain query that returns a value.
    let t = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond, t.wMilliseconds
    )
}

/// Appends one line, rotating first when the file would pass its size limit.
fn append(dir: &Path, line: &str) {
    let names = file_names();
    let current = dir.join(&names[0]);
    let len = fs::metadata(&current).map_or(0, |m| m.len());
    if needs_rotation(len, line.len() as u64) {
        rotate(dir, &names);
    }
    if let Ok(mut f) = open_append(&current) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn rotate(dir: &Path, names: &[String]) {
    let _ = fs::remove_file(dir.join(&names[names.len() - 1]));
    for i in (0..names.len() - 1).rev() {
        let _ = fs::rename(dir.join(&names[i]), dir.join(&names[i + 1]));
    }
}

fn open_append(path: &Path) -> std::io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

/// The release build aborts on panic, so the writer thread may never run again: the hook writes
/// its line itself, then hands over to the default hook.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "panic".into());
        if let Some(dir) = DIR.get() {
            append(dir, &format_line("PANIC", &format!("{what}{place}")));
        }
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_rotation_shifts_files_and_drops_the_oldest() {
        let dir = std::env::temp_dir().join(format!("snaprkaps-log-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        let names = file_names();
        for (i, n) in names.iter().enumerate() {
            fs::write(dir.join(n), format!("file{i}")).expect("seed");
        }
        rotate(&dir, &names);
        assert!(!dir.join(&names[0]).exists());
        assert_eq!(fs::read_to_string(dir.join(&names[1])).expect("1"), "file0");
        assert_eq!(fs::read_to_string(dir.join(&names[2])).expect("2"), "file1");
        append(&dir, "line\n");
        assert_eq!(
            fs::read_to_string(dir.join(&names[0])).expect("0"),
            "line\n"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn log_rotation_line_format_has_time_and_level() {
        let line = format_line("WARN", "two\nlines");
        assert!(line.ends_with(" WARN  two lines\n"), "{line}");
        assert_eq!(line.matches('\n').count(), 1);
    }
}
