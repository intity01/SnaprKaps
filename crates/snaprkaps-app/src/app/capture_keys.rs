//! What the Windows capture keys do once SnaprKaps has taken them, and turning that on and off.

use snaprkaps_capture::monitors;
use snaprkaps_core::capture_keys::CaptureKey;
use snaprkaps_core::Cut;

use super::app_capture::capture_app_window;
use super::App;
use crate::win_keys::Takeover;
use crate::{applog, config, host, hotkey};

impl App {
    /// Installs or removes the keyboard hook to match the settings.
    pub(super) fn sync_takeover(&mut self) {
        if !self.settings.replace_windows_keys {
            self.takeover = None;
            return;
        }
        if self.takeover.is_some() {
            return;
        }
        match Takeover::start(self.owner) {
            Ok(running) => self.takeover = Some(running),
            Err(why) => {
                let what = host::pick(
                    "ใช้ปุ่มแทน Windows ไม่ได้ ปุ่มลัดของ SnaprKaps ยังใช้ได้",
                    "SnaprKaps could not take over the Windows capture keys; its own shortcuts still work",
                );
                host::warn_async(format!("{what}: {why}"));
            }
        }
    }

    /// After the old version was closed: take the shortcuts again and say how it went.
    pub fn retry_shortcuts(&mut self) {
        let mut problems = Vec::new();
        if hotkey::reregister(self.owner, &self.settings, &mut problems) {
            let head = host::pick(
                "ยังใช้ปุ่มลัดบางปุ่มไม่ได้ ลองเลือกปุ่มอื่นใน ตั้งค่า > ปุ่มลัด",
                "Some shortcuts are still taken; pick other keys in Settings > Shortcuts",
            );
            host::warn_async(format!("{head}\n\n{}", problems.join("\n")));
        } else {
            applog::info("all shortcuts registered after closing the old version");
        }
    }

    /// A taken key: `front` is the window that was in front when it was pressed.
    pub fn on_capture_key(&mut self, key: CaptureKey, front: isize) {
        // A capture is already open: the key was still taken, and there is nothing to add.
        if self.session.is_some() {
            return;
        }
        match key {
            CaptureKey::Bar => self.begin(),
            CaptureKey::ActiveWindow => capture_app_window(self, front),
            CaptureKey::SaveAllScreens => self.capture_all_screens_to_file(),
            // The hook delivers these as the hotkey itself.
            CaptureKey::Own(_) => {}
        }
    }

    /// Every screen to the clipboard and to a file, whether or not auto-save is on.
    fn capture_all_screens_to_file(&mut self) {
        let (desktop, handles) = monitors::current();
        let everything = desktop.bounds();
        let was = self.saver.clone();
        if was.is_none() {
            let mut saving = self.settings.clone();
            saving.autosave = true;
            self.saver = config::make_saver(self.owner, config::WM_PROBLEM, &saving);
        }
        // The saver finishes its queue even after this clone is dropped.
        self.capture_direct(&desktop, &handles, (everything, Cut::Rect), false);
        self.saver = was;
    }
}
