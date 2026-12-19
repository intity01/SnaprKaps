//! The recording bar's last audio-device picks, kept in `record_devices.txt` next to
//! `settings.toml` (they are remembered state, not settings, so they have no UI control).
//!
//! Format: `system=<id>` and `mic=<id>` lines; a missing or empty value means Windows default.

use std::io;
use std::path::Path;

use crate::files::write_atomic;

/// Device ids picked on the recording bar; `None` is the Windows default device.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordDevices {
    pub system_id: Option<String>,
    pub mic_id: Option<String>,
}

/// Reads picks from file text; unknown lines are ignored.
pub fn parse_record_devices(text: &str) -> RecordDevices {
    let mut out = RecordDevices::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        let value = (!value.is_empty()).then(|| value.to_string());
        match key.trim() {
            "system" => out.system_id = value,
            "mic" => out.mic_id = value,
            _ => {}
        }
    }
    out
}

/// File text for `devs`.
pub fn format_record_devices(devs: &RecordDevices) -> String {
    format!(
        "system={}\nmic={}\n",
        devs.system_id.as_deref().unwrap_or(""),
        devs.mic_id.as_deref().unwrap_or("")
    )
}

/// Loads the picks; a missing or unreadable file gives the Windows defaults.
pub fn load_record_devices(path: &Path) -> RecordDevices {
    std::fs::read_to_string(path)
        .map(|t| parse_record_devices(&t))
        .unwrap_or_default()
}

/// Saves the picks atomically, creating the folder if needed.
pub fn save_record_devices(path: &Path, devs: &RecordDevices) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_atomic(path, format_record_devices(devs).as_bytes(), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_ids_and_defaults() {
        let devs = RecordDevices {
            system_id: Some("{0.0.0.00000000}.{abc}".into()),
            mic_id: None,
        };
        assert_eq!(parse_record_devices(&format_record_devices(&devs)), devs);
        assert_eq!(parse_record_devices(""), RecordDevices::default());
        assert_eq!(
            parse_record_devices("junk\nmic= x \nother=1")
                .mic_id
                .as_deref(),
            Some("x")
        );
    }

    #[test]
    fn saves_and_loads_from_disk() {
        let dir = std::env::temp_dir().join(format!("snaprkaps-recdev-{}", std::process::id()));
        let path = dir.join("record_devices.txt");
        assert_eq!(load_record_devices(&path), RecordDevices::default());
        let devs = RecordDevices {
            system_id: None,
            mic_id: Some("mic-1".into()),
        };
        save_record_devices(&path, &devs).unwrap();
        assert_eq!(load_record_devices(&path), devs);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
