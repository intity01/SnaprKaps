//! The recording bar's last format, frame rate and output size, kept in `record_picks.txt`
//! next to `settings.toml`: remembered state changed on the bar itself, like the device picks
//! in `record_devices.txt`, so it has no control in the settings window.
//!
//! Format: `format=<mp4|gif>`, `mp4_fps=<n>`, `gif_fps=<n>` and `size=<key>` lines; a missing,
//! empty or unreadable value means the default (the recorder picks MP4, 30 / 15 fps, Auto).

use std::io;
use std::path::Path;

use crate::files::write_atomic;

/// Bar picks as text; `None` means the default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordPicks {
    /// `mp4` or `gif`.
    pub format: Option<String>,
    pub mp4_fps: Option<u32>,
    pub gif_fps: Option<u32>,
    /// Output size key (`auto`, `1080p`, `720p`, `original`).
    pub size: Option<String>,
}

/// Reads picks from file text; unknown lines are ignored.
pub fn parse_record_picks(text: &str) -> RecordPicks {
    let mut out = RecordPicks::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let value = (!value.is_empty()).then(|| value.to_string());
        match key.trim() {
            "format" => out.format = value,
            "mp4_fps" => out.mp4_fps = value.and_then(|v| v.parse().ok()),
            "gif_fps" => out.gif_fps = value.and_then(|v| v.parse().ok()),
            "size" => out.size = value,
            _ => {}
        }
    }
    out
}

/// File text for `picks`.
pub fn format_record_picks(picks: &RecordPicks) -> String {
    format!(
        "format={}\nmp4_fps={}\ngif_fps={}\nsize={}\n",
        picks.format.as_deref().unwrap_or(""),
        picks.mp4_fps.map(|f| f.to_string()).unwrap_or_default(),
        picks.gif_fps.map(|f| f.to_string()).unwrap_or_default(),
        picks.size.as_deref().unwrap_or("")
    )
}

/// Loads the picks; a missing or unreadable file gives the defaults.
pub fn load_record_picks(path: &Path) -> RecordPicks {
    std::fs::read_to_string(path)
        .map(|t| parse_record_picks(&t))
        .unwrap_or_default()
}

/// Saves the picks atomically, creating the folder if needed.
pub fn save_record_picks(path: &Path, picks: &RecordPicks) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_atomic(path, format_record_picks(picks).as_bytes(), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_size_pick_round_trips_with_format_and_fps() {
        let picks = RecordPicks {
            format: Some("gif".into()),
            mp4_fps: Some(60),
            gif_fps: Some(20),
            size: Some("720p".into()),
        };
        assert_eq!(parse_record_picks(&format_record_picks(&picks)), picks);
        assert_eq!(parse_record_picks(""), RecordPicks::default());
        let odd = parse_record_picks("junk\nmp4_fps=lots\nsize= 1080p \n");
        assert_eq!((odd.mp4_fps, odd.size.as_deref()), (None, Some("1080p")));
    }

    #[test]
    fn record_size_pick_saves_and_loads_from_disk() {
        let dir = std::env::temp_dir().join(format!("snaprkaps-recpick-{}", std::process::id()));
        let path = dir.join("record_picks.txt");
        assert_eq!(load_record_picks(&path), RecordPicks::default());
        let picks = RecordPicks {
            size: Some("original".into()),
            ..RecordPicks::default()
        };
        save_record_picks(&path, &picks).unwrap();
        assert_eq!(load_record_picks(&path), picks);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
