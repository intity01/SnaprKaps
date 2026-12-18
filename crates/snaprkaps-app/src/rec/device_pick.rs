//! The lists over the setup bar (open, pick, close on Esc or an outside click) and Esc to
//! cancel setup.

use snaprkaps_record::{list_audio_devices, AudioDevice};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_LBUTTON};

use super::bar_cmd::{BarPhase, DeviceMenu, Menu};
use super::countdown::key_hit;
use super::RecordController;

impl RecordController {
    /// Opens or closes the list of sizes and frame rates.
    pub(super) fn toggle_video_menu(&mut self) {
        self.view.menu = match self.view.menu {
            Some(Menu::Video) => None,
            _ => Some(Menu::Video),
        };
        // Forget clicks made before the list opened.
        let _ = key_hit(VK_LBUTTON.0);
    }

    /// Opens the device list for desktop audio (`loopback`) or the mic; closes it if that list
    /// is already open.
    pub(super) fn toggle_device_menu(&mut self, loopback: bool) {
        if matches!(&self.view.menu, Some(Menu::Devices(m)) if m.loopback == loopback) {
            self.view.menu = None;
            return;
        }
        // Forget clicks made before the list opened.
        let _ = key_hit(VK_LBUTTON.0);
        let devices = list_audio_devices(loopback);
        let current = if loopback {
            self.audio_devices.system_id.as_deref()
        } else {
            self.audio_devices.mic_id.as_deref()
        };
        self.view.menu = Some(Menu::Devices(DeviceMenu {
            loopback,
            names: devices.iter().map(|d| d.name.clone()).collect(),
            selected: selected_index(&devices, current),
        }));
        self.menu_devices = devices;
    }

    /// Applies row `idx` of the open list (0 = Windows default) and closes the list.
    pub(super) fn pick_device(&mut self, idx: usize) {
        let Some(Menu::Devices(menu)) = self.view.menu.take() else {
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

impl RecordController {
    /// Timer-tick keys during setup. Esc (with the pointer on the bar or the recording area)
    /// closes an open list, otherwise it asks to cancel (returns true); a click outside
    /// the bar closes the list.
    pub(super) fn setup_tick(&mut self) -> bool {
        if self.view.phase != BarPhase::Setup {
            return false;
        }
        if key_hit(VK_ESCAPE.0) && self.pointer_on_capture() {
            if self.view.menu.take().is_none() {
                return true;
            }
            self.bar_win.update(self.view.clone());
            return false;
        }
        if self.view.menu.is_some() && key_hit(VK_LBUTTON.0) && !self.bar_win.contains_cursor() {
            self.view.menu = None;
            self.bar_win.update(self.view.clone());
        }
        false
    }
}

fn selected_index(devices: &[AudioDevice], current: Option<&str>) -> Option<usize> {
    let id = current?;
    devices.iter().position(|d| d.id == id)
}

/// The device with this id, by name; the id is dropped if it is not there any more.
pub(super) fn resolve_device_name(loopback: bool, id: &mut Option<String>) -> Option<String> {
    let target = id.as_deref()?;
    let found = list_audio_devices(loopback)
        .into_iter()
        .find(|d| d.id == target)
        .map(|d| d.name);
    if found.is_none() {
        *id = None;
    }
    found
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
