//! One SnaprKaps process: captures with auto-save off or on, then (optionally) editor rounds.
//!
//! SnaprKaps gets its own settings file from `--settings`, so the user's
//! `%APPDATA%\SnaprKaps\settings.toml` is never read, created or changed, and a hotkey changed
//! there cannot break the benchmark. Everything the run writes lives in the temp folder and is
//! deleted at the end.

use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

use crate::editor;
use crate::process::{self, Snapr};
use crate::report::{json_number, Result as Measured};
use crate::run::{drag_points, one_capture, SETTLE};
use crate::watch::{self, ClipboardWatch};
use crate::{input, Args};

/// The settings SnaprKaps runs with: the default hotkey, and auto-save into `folder` if given.
pub fn settings_text(folder: Option<&Path>) -> String {
    let mut s = String::from("# written by snaprkaps-bench for one run, deleted afterwards\n");
    s += "hotkey = \"Ctrl+Alt+S\"\n";
    match folder {
        Some(f) => {
            let quoted = f
                .display()
                .to_string()
                .replace('\\', "\\\\")
                .replace('"', "\\\"");
            s += &format!("autosave = true\nautosave_folder = \"{quoted}\"\n");
        }
        None => s += "autosave = false\n",
    }
    s
}

/// A run's temporary files, deleted when dropped.
pub struct Files {
    pub trace: PathBuf,
    settings: PathBuf,
    folder: PathBuf,
}

impl Drop for Files {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.trace);
        let _ = std::fs::remove_file(&self.settings);
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Starts a SnaprKaps of its own with the settings `text` and waits until it is ready.
pub fn start(args: &Args, name: &str, text: &str) -> Result<(Snapr, Files), String> {
    if process::already_running() {
        return Err("SnaprKaps is already running; quit it from the tray first".into());
    }
    let app = args
        .app
        .clone()
        .or_else(process::default_app)
        .ok_or("SnaprKaps.exe not found; build it or pass --app")?;
    let tag = format!("snaprkaps-bench-{}-{name}", std::process::id());
    let tmp = std::env::temp_dir();
    let files = Files {
        trace: tmp.join(format!("{tag}.jsonl")),
        settings: tmp.join(format!("{tag}.toml")),
        folder: tmp.join(&tag),
    };
    let _ = std::fs::remove_file(&files.trace);
    std::fs::write(&files.settings, text)
        .map_err(|e| format!("cannot write {}: {e}", files.settings.display()))?;
    let settings = (!args.no_settings).then_some(files.settings.as_path());
    let mut proc = Snapr::launch(&app, &files.trace, settings)
        .map_err(|e| format!("cannot start {}: {e}", app.display()))?;
    sleep(Duration::from_millis(1500));
    if !proc.is_alive() {
        return Err("SnaprKaps exited at startup".into());
    }
    Ok((proc, files))
}

pub fn bench(args: &Args, clip: &ClipboardWatch, autosave: bool) -> Result<Measured, String> {
    if args.no_settings && autosave {
        return Err("--no-settings cannot run the autosave scenario".into());
    }
    // The folder shares the settings file's tag so that one `Files` drop removes both.
    let name = if autosave { "autosave" } else { "plain" };
    let folder =
        std::env::temp_dir().join(format!("snaprkaps-bench-{}-{name}", std::process::id()));
    if autosave {
        std::fs::create_dir_all(&folder)
            .map_err(|e| format!("cannot create {}: {e}", folder.display()))?;
    }
    let text = settings_text(autosave.then_some(folder.as_path()));
    let (proc, files) = start(args, name, &text)?;
    let mut r = Measured {
        name: if autosave {
            "snaprkaps-autosave"
        } else {
            "snaprkaps"
        },
        runs: args.runs,
        autosave,
        refresh_ms: watch::refresh_ms(),
        ..Default::default()
    };
    for i in 0..args.runs {
        match one_capture(
            clip,
            input::snapr_hotkey,
            watch::snaprkaps_overlay_visible,
            !args.no_toast,
            drag_points(),
        ) {
            Ok(s) => {
                r.key_to_visible.push(s.visible);
                r.up_to_clipboard.push(s.clipboard);
                r.up_to_toast.extend(s.toast);
            }
            Err(step) => {
                r.failures += 1;
                eprintln!("run {}: {}: {step}", i + 1, r.name);
                watch::dismiss_snapr();
            }
        }
        sleep(SETTLE);
    }
    sleep(Duration::from_secs(2));
    if let Some((ws, private)) = proc.memory_mb() {
        r.idle_mb = Some(ws);
        r.idle_private_mb = Some(private);
    }
    let found = autosave.then(|| count_png(&files.folder));
    if !autosave && args.scenario.editor {
        r.editor = Some(editor::rounds(args.runs, clip, &proc));
    }
    drop(proc);
    let lines = std::fs::read_to_string(&files.trace).unwrap_or_default();
    let copied = read_trace(&lines, &mut r);
    r.files = found.map(|f| (copied, f));
    Ok(r)
}

fn count_png(folder: &Path) -> usize {
    std::fs::read_dir(folder)
        .map(|d| {
            d.flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x == "png"))
                .count()
        })
        .unwrap_or(0)
}

/// Adds SnaprKaps's own timings to `r`; returns how many captures it copied.
pub fn read_trace(lines: &str, r: &mut Measured) -> usize {
    let mut copied = 0;
    let mut frames = Vec::new();
    for line in lines.lines() {
        if line.contains("\"bar_in_first_frame\":") {
            frames.push(line.contains("\"bar_in_first_frame\":true"));
        }
        if line.contains("\"copied\":false") {
            eprintln!("SnaprKaps reported a capture it could not copy: {line}");
        }
        if line.contains("\"copied\":true") {
            copied += 1;
        }
        let n = |k: &str| json_number(line, k);
        if let (Some(o), Some(c), Some(f)) = (
            n("hotkey_to_overlay_ms"),
            n("up_to_clipboard_ms"),
            n("max_frame_ms"),
        ) {
            r.internal_overlay.push(o);
            r.internal_clipboard.push(c);
            r.max_frame.push(f);
            r.internal_toast
                .extend(n("up_to_toast_ms").filter(|t| *t > 0.0));
        }
        let Some(e) = r.editor.as_mut() else {
            continue;
        };
        if let Some(v) = n("editor_first_frame_ms") {
            if line.contains("\"cold\":true") {
                e.cold.push(v);
            } else {
                e.warm.push(v);
            }
        }
        if let (Some(f), Some(g), Some(c)) =
            (n("pen_max_frame_ms"), n("pen_max_gap_ms"), n("pen_frames"))
        {
            e.pen_max_frame.push(f);
            e.pen_max_gap.push(g);
            e.pen_max_present.extend(n("pen_max_present_ms"));
            e.pen_frames.push(c);
        }
    }
    // Every capture must have had the bar, not just one of them.
    r.bar_in_first_frame = !frames.is_empty() && frames.iter().all(|f| *f);
    copied
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Editor;

    #[test]
    fn settings_quote_the_folder() {
        let s = settings_text(Some(Path::new(r"C:\Temp\a b")));
        assert!(s.contains("autosave = true"));
        assert!(s.contains(r#"autosave_folder = "C:\\Temp\\a b""#), "{s}");
        assert!(settings_text(None).contains("autosave = false"));
    }

    #[test]
    fn snapr_reads_the_settings_without_problems() {
        let dir = Path::new(r"C:\Temp\SnaprKaps bench 'q'");
        let (s, problems) = snaprkaps_settings::parse(&settings_text(Some(dir)));
        assert!(problems.is_empty(), "{problems:?}");
        assert!(s.autosave);
        assert_eq!(s.autosave_folder.as_deref(), Some(dir));
        assert_eq!(s.hotkey, snaprkaps_settings::Hotkey::default());
        let (s, problems) = snaprkaps_settings::parse(&settings_text(None));
        assert!(problems.is_empty() && !s.autosave);
    }

    #[test]
    fn trace_lines_go_to_the_right_place() {
        let lines = concat!(
            "{\"hotkey_to_overlay_ms\":9.000,\"up_to_clipboard_ms\":7.000,",
            "\"up_to_toast_ms\":11.000,\"max_frame_ms\":2.000,\"copied\":true}\n",
            "{\"editor_first_frame_ms\":80.000,\"cold\":true}\n",
            "{\"editor_first_frame_ms\":30.000,\"cold\":false}\n",
            "{\"pen_frames\":60,\"pen_max_frame_ms\":3.000,\"pen_max_present_ms\":7.000,\"pen_max_gap_ms\":9.000}\n",
            "{\"editors_closed\":true}\n"
        );
        let mut r = Measured {
            editor: Some(Editor::default()),
            ..Default::default()
        };
        assert_eq!(read_trace(lines, &mut r), 1);
        assert!(!r.bar_in_first_frame, "no line reported the bar");
        let bar = |on: bool| format!("{{\"bar_in_first_frame\":{on}}}\n");
        let mut one = Measured::default();
        read_trace(&(bar(true) + &bar(false)), &mut one);
        assert!(!one.bar_in_first_frame, "one frame without the bar fails");
        read_trace(&(bar(true) + &bar(true)), &mut one);
        assert!(one.bar_in_first_frame);
        assert_eq!(r.internal_toast, vec![11.0]);
        let e = r.editor.unwrap();
        assert_eq!((e.cold, e.warm), (vec![80.0], vec![30.0]));
        assert_eq!(e.pen_frames, vec![60.0]);
        assert_eq!(e.pen_max_present, vec![7.0]);
    }
}
