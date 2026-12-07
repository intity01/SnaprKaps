//! Opening the audio-device list on the setup bar and applying a pick from it.

use snaprkaps_record::{list_audio_devices, AudioDevice};

use super::bar_layout::DeviceMenu;
use super::RecordController;

impl RecordController {
    /// Opens the device list for desktop audio (`loopback`) or the mic; closes it if that list
    /// is already open.
    pub(super) fn toggle_device_menu(&mut self, loopback: bool) {
        if self
            .view
            .device_menu
            .as_ref()
            .is_some_and(|m| m.loopback == loopback)
        {
            self.view.device_menu = None;
            return;
        }
        let devices = list_audio_devices(loopback);
        let current = if loopback {
            self.audio_devices.system_id.as_deref()
        } else {
            self.audio_devices.mic_id.as_deref()
        };
        self.view.device_menu = Some(DeviceMenu {
            loopback,
            names: devices.iter().map(|d| d.name.clone()).collect(),
            selected: selected_index(&devices, current),
        });
        self.menu_devices = devices;
    }

    /// Applies row `idx` of the open list (0 = Windows default) and closes the list.
    pub(super) fn pick_device(&mut self, idx: usize) {
        let Some(menu) = self.view.device_menu.take() else {
            return;
        };
        let devices = std::mem::take(&mut self.menu_devices);
        let picked = idx.checked_sub(1).and_then(|i| devices.get(i));
        let id = picked.map(|d| d.id.clone());
        let name = picked.map(|d| d.name.clone());
        if menu.loopback {
            self.audio_devices.system_id = id;
            self.view.system_device = name;
            self.view.audio.system = true;
        } else {
            self.audio_devices.mic_id = id;
            self.view.mic_device = name;
            self.view.audio.mic = true;
        }
    }
}

fn selected_index(devices: &[AudioDevice], current: Option<&str>) -> Option<usize> {
    let id = current?;
    devices.iter().position(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_index_finds_the_current_id_or_falls_back_to_default() {
        let devs = vec![
            AudioDevice {
                id: "a".into(),
                name: "A".into(),
            },
            AudioDevice {
                id: "b".into(),
                name: "B".into(),
            },
        ];
        assert_eq!(selected_index(&devs, Some("b")), Some(1));
        assert_eq!(selected_index(&devs, Some("gone")), None);
        assert_eq!(selected_index(&devs, None), None);
    }
}
