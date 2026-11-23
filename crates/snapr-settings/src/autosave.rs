//! Auto-save: PNG files written on a background thread, never over an existing file.

use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};

use snapr_annotate::{png, Image};

/// The `n`th candidate for `name`: `n == 1` is `name` itself, then `stem_2.ext`, `stem_3.ext`…
pub fn unique_name(name: &str, n: u32) -> String {
    if n <= 1 {
        return name.to_string();
    }
    match name.rsplit_once('.') {
        Some((stem, ext)) => format!("{stem}_{n}.{ext}"),
        None => format!("{name}_{n}"),
    }
}

/// How many `_N` suffixes to try before giving up.
const MAX_TRIES: u32 = 1000;

struct Job {
    image: Image,
    name: String,
}

/// Sends images to the writer thread. Cheap to clone; the thread ends with the last clone.
#[derive(Clone)]
pub struct Saver {
    tx: Sender<Job>,
}

impl Saver {
    /// Starts the writer thread for `folder` (created on the first save). Failures are passed
    /// to `on_error` as a sentence, on the writer thread.
    pub fn start(folder: PathBuf, on_error: impl Fn(String) + Send + 'static) -> Self {
        let (tx, rx) = channel::<Job>();
        // If the thread cannot start, the receiver is dropped and `save` returns false.
        let _ = std::thread::Builder::new()
            .name("snapr-autosave".into())
            .spawn(move || {
                for job in rx {
                    if let Err(e) = write(&folder, &job) {
                        on_error(format!(
                            "Auto-save could not write {} in {}: {e}",
                            job.name,
                            folder.display()
                        ));
                    }
                }
            });
        Self { tx }
    }

    /// Queues `image` to be written as `name` (made unique in the folder). Returns at once;
    /// `false` when the writer thread is gone.
    pub fn save(&self, image: Image, name: String) -> bool {
        self.tx.send(Job { image, name }).is_ok()
    }
}

fn write(folder: &Path, job: &Job) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(folder)?;
    let bytes = png::encode(&job.image).map_err(std::io::Error::other)?;
    for n in 1..=MAX_TRIES {
        let path = folder.join(unique_name(&job.name, n));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => {
                f.write_all(&bytes)?;
                return Ok(path);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::new(
        ErrorKind::AlreadyExists,
        "too many files with this name",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    #[test]
    fn names_count_up() {
        assert_eq!(unique_name("snapr_x.png", 1), "snapr_x.png");
        assert_eq!(unique_name("snapr_x.png", 2), "snapr_x_2.png");
        assert_eq!(unique_name("snapr_x_edited.png", 3), "snapr_x_edited_3.png");
        assert_eq!(unique_name("plain", 2), "plain_2");
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("snapr-autosave-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    fn wait_for(cond: impl Fn() -> bool) {
        let t = Instant::now();
        while !cond() && t.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn writes_pngs_without_overwriting() {
        let dir = temp_dir("ok");
        let errors = Arc::new(Mutex::new(Vec::new()));
        let e = errors.clone();
        let saver = Saver::start(dir.join("sub"), move |m| e.lock().unwrap().push(m));
        for _ in 0..3 {
            assert!(saver.save(Image::filled(4, 3, [1, 2, 3, 255]), "shot.png".into()));
        }
        let sub = dir.join("sub");
        wait_for(|| sub.join("shot_3.png").exists());
        for n in ["shot.png", "shot_2.png", "shot_3.png"] {
            let bytes = std::fs::read(sub.join(n)).unwrap();
            assert_eq!(&bytes[..4], b"\x89PNG", "{n}");
        }
        assert!(errors.lock().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reports_failures_instead_of_panicking() {
        let dir = temp_dir("bad");
        std::fs::create_dir_all(&dir).unwrap();
        let blocker = dir.join("not-a-folder");
        std::fs::write(&blocker, b"x").unwrap();
        let errors = Arc::new(Mutex::new(Vec::new()));
        let e = errors.clone();
        let saver = Saver::start(blocker, move |m| e.lock().unwrap().push(m));
        saver.save(Image::filled(2, 2, [0, 0, 0, 255]), "a.png".into());
        wait_for(|| !errors.lock().unwrap().is_empty());
        let got = errors.lock().unwrap().clone();
        assert_eq!(got.len(), 1);
        assert!(
            got[0].starts_with("Auto-save could not write a.png"),
            "{got:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
