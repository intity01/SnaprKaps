//! The recording bar's audio-device picks: read once from `record_devices.txt`, then kept in
//! memory and written back after every recording session.

use std::sync::Mutex;

use snaprkaps_record::AudioDeviceSelection;

use crate::config;

/// `None` until first read from `record_devices.txt`.
static RECORD_AUDIO_DEVS: Mutex<Option<AudioDeviceSelection>> = Mutex::new(None);

pub(super) fn load_audio_devices() -> AudioDeviceSelection {
    let Ok(mut g) = RECORD_AUDIO_DEVS.lock() else {
        return AudioDeviceSelection::default();
    };
    g.get_or_insert_with(|| {
        let d = config::record_devices_path()
            .map(|p| snaprkaps_settings::load_record_devices(&p))
            .unwrap_or_default();
        AudioDeviceSelection {
            system_id: d.system_id,
            mic_id: d.mic_id,
        }
    })
    .clone()
}

pub(super) fn save_audio_devices(devs: AudioDeviceSelection) {
    if let Some(p) = config::record_devices_path() {
        let d = snaprkaps_settings::RecordDevices {
            system_id: devs.system_id.clone(),
            mic_id: devs.mic_id.clone(),
        };
        let _ = snaprkaps_settings::save_record_devices(&p, &d);
    }
    if let Ok(mut g) = RECORD_AUDIO_DEVS.lock() {
        *g = Some(devs);
    }
}
