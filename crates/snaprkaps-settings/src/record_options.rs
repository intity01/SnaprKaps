//! The `[record]` section: where clips go, what clicking the "saved" notice opens, the
//! countdown and which sound is on when a recording starts (SNAPR-017, Settings > Record).
//! Size and frame rate stay in `record_picks.txt` because the bar changes them too.

use std::path::PathBuf;

use toml::Table;
use toml_edit::{DocumentMut, Item, Table as EditTable};

use crate::bar_options::parse_switches;
use crate::Settings;

/// Countdown lengths the Record tab offers, in seconds (0 = off).
pub const COUNTDOWN_CHOICES: [u32; 3] = [0, 3, 5];

/// Output sizes the recorder offers: (`record_picks.txt` key, label). One size for MP4 and GIF.
pub const RECORD_SIZES: [(&str, &str); 4] = [
    ("auto", "Auto"),
    ("1080p", "1080p"),
    ("720p", "720p"),
    ("original", "Full"),
];
/// Frame rates the recorder offers for MP4 and for GIF.
pub const MP4_FPS: [u32; 2] = [30, 60];
pub const GIF_FPS: [u32; 2] = [15, 20];

/// What clicking the notice after a recording opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeClick {
    /// The clip itself, in the default player.
    Clip,
    /// The folder, with the clip selected.
    Folder,
}

impl NoticeClick {
    pub fn as_str(self) -> &'static str {
        match self {
            NoticeClick::Clip => "clip",
            NoticeClick::Folder => "folder",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordOptions {
    /// Where clips are written, whether or not screenshot auto-save is on;
    /// `None` = the caller's default (Videos\SnaprKaps).
    pub clips_folder: Option<PathBuf>,
    pub notice_click: NoticeClick,
    /// Seconds before recording starts (one of `COUNTDOWN_CHOICES`).
    pub countdown_s: u32,
    /// Record computer sound from the start.
    pub system_audio: bool,
    /// Record the microphone from the start.
    pub mic: bool,
}

impl Default for RecordOptions {
    fn default() -> Self {
        Self {
            clips_folder: None,
            notice_click: NoticeClick::Clip,
            countdown_s: 3,
            system_audio: true,
            mic: false,
        }
    }
}

const KNOWN: [&str; 5] = [
    "clips_folder",
    "notice_click",
    "countdown",
    "system_audio",
    "mic",
];

pub(crate) fn parse_record(table: &Table, out: &mut RecordOptions, problems: &mut Vec<String>) {
    for k in table.keys().filter(|k| !KNOWN.contains(&k.as_str())) {
        problems.push(format!("unknown setting \"record.{k}\" (ignored)"));
    }
    let switches = [
        ("system_audio", &mut out.system_audio),
        ("mic", &mut out.mic),
    ];
    parse_switches(table, "record", switches, problems);
    if let Some(v) = table.get("countdown") {
        match v
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|n| COUNTDOWN_CHOICES.contains(n))
        {
            Some(n) => out.countdown_s = n,
            None => problems.push("record.countdown: expected 0, 3 or 5; using the default".into()),
        }
    }
    if let Some(v) = table.get("notice_click") {
        match v.as_str().map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("clip") => out.notice_click = NoticeClick::Clip,
            Some("folder") => out.notice_click = NoticeClick::Folder,
            _ => problems.push(
                "record.notice_click: expected \"clip\" or \"folder\"; using the default".into(),
            ),
        }
    }
    if let Some(v) = table.get("clips_folder") {
        match v.as_str().map(PathBuf::from) {
            Some(p) if p.is_absolute() => out.clips_folder = Some(p),
            _ => {
                problems.push("record.clips_folder: expected a full path; using the default".into())
            }
        }
    }
}

pub(crate) fn write_record_changes(doc: &mut DocumentMut, old: &Settings, new: &Settings) {
    // Without [record] the clips folder is read from autosave_folder (see `parse`), so a file
    // with one gets the table, and the clips folder in words.
    let split = doc.get("record").is_none()
        && (new.autosave_folder.is_some() || new.record.clips_folder.is_some());
    if split {
        doc["record"] = Item::Table(EditTable::new());
    }
    let (old, new) = (&old.record, &new.record);
    let mut set = |key: &str, value: Option<Item>| {
        if !doc.get("record").is_some_and(Item::is_table) {
            doc["record"] = Item::Table(EditTable::new());
        }
        let t = doc["record"]
            .as_table_mut()
            .expect("just made a table above");
        match value {
            Some(v) => t[key] = v,
            None => {
                t.remove(key);
            }
        }
    };
    if new.clips_folder != old.clips_folder || (split && new.clips_folder.is_some()) {
        let v = new
            .clips_folder
            .as_ref()
            .map(|p| toml_edit::value(p.display().to_string()));
        set("clips_folder", v);
    }
    if new.notice_click != old.notice_click {
        set(
            "notice_click",
            Some(toml_edit::value(new.notice_click.as_str())),
        );
    }
    if new.countdown_s != old.countdown_s {
        set(
            "countdown",
            Some(toml_edit::value(i64::from(new.countdown_s))),
        );
    }
    if new.system_audio != old.system_audio {
        set("system_audio", Some(toml_edit::value(new.system_audio)));
    }
    if new.mic != old.mic {
        set("mic", Some(toml_edit::value(new.mic)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse, update_toml};

    #[test]
    fn settings_migrate_old_files_without_record_read_as_defaults() {
        let (s, problems) = parse("autosave = true\nautosave_folder = 'D:\\Shots'\n");
        assert!(problems.is_empty(), "{problems:?}");
        let shots = Some(PathBuf::from(r"D:\Shots"));
        assert_eq!(s.record.clips_folder, shots, "clips stay where they were");
        let rest = RecordOptions {
            clips_folder: None,
            ..s.record
        };
        assert_eq!(rest, RecordOptions::default());
    }

    #[test]
    fn settings_migrate_splits_the_clips_folder_at_the_first_save() {
        let text = "autosave_folder = 'D:\\Shots'\n";
        let (old, _) = parse(text);

        // Any other change writes the clips folder down; a new screenshots folder leaves it.
        let mut new = old.clone();
        new.width = 9.0;
        let saved = update_toml(Some(text), &old, &new).unwrap();
        let mut moved = new.clone();
        moved.autosave_folder = Some(PathBuf::from(r"E:\New"));
        let saved = update_toml(Some(&saved), &new, &moved).unwrap();
        assert_eq!(parse(&saved).0, moved);

        // Taking the screenshots folder back to the default leaves the clips where they are.
        let mut shots = old.clone();
        shots.autosave_folder = None;
        let saved = update_toml(Some(text), &old, &shots).unwrap();
        assert_eq!(parse(&saved).0, shots);

        // "Use default" lasts too.
        let mut default = old.clone();
        default.record.clips_folder = None;
        let saved = update_toml(Some(text), &old, &default).unwrap();
        assert_eq!(parse(&saved).0.record.clips_folder, None);

        // A first screenshots folder chosen now does not move the clips.
        let start = Settings::default();
        let mut first = start.clone();
        first.autosave_folder = Some(PathBuf::from(r"D:\Shots"));
        let saved = update_toml(None, &start, &first).unwrap();
        assert_eq!(parse(&saved).0.record.clips_folder, None);
    }

    #[test]
    fn clips_folder_reads_writes_and_rejects_relative_paths() {
        let (s, problems) = parse(
            "[record]\nclips_folder = 'E:\\Clips'\nnotice_click = \"folder\"\ncountdown = 5\n\
             system_audio = false\nmic = true\n",
        );
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(s.record.clips_folder, Some(PathBuf::from(r"E:\Clips")));
        assert_eq!(s.record.notice_click, NoticeClick::Folder);
        assert_eq!(s.record.countdown_s, 5);
        assert!(!s.record.system_audio && s.record.mic);

        let (s, problems) =
            parse("[record]\nclips_folder = 'rel'\ncountdown = 4\nnotice_click = 1\nx = 1\n");
        assert_eq!(s.record, RecordOptions::default());
        assert_eq!(problems.len(), 4, "{problems:?}");
    }

    #[test]
    fn notice_click_and_countdown_write_only_what_changed() {
        let old = Settings::default();
        let mut new = old.clone();
        new.record.notice_click = NoticeClick::Folder;
        new.record.countdown_s = 0;
        let text = update_toml(Some("# mine\n"), &old, &new).unwrap();
        assert!(text.contains("# mine") && text.contains("[record]"));
        assert!(text.contains("notice_click = \"folder\"") && text.contains("countdown = 0"));
        assert!(!text.contains("mic") && !text.contains("clips_folder"));
        assert_eq!(parse(&text).0.record, new.record);

        let mut back = new.clone();
        back.record.clips_folder = Some(PathBuf::from(r"E:\Clips"));
        let text2 = update_toml(Some(&text), &new, &back).unwrap();
        let mut gone = back.clone();
        gone.record.clips_folder = None;
        let text3 = update_toml(Some(&text2), &back, &gone).unwrap();
        assert!(text2.contains("clips_folder") && !text3.contains("clips_folder"));
    }
}
