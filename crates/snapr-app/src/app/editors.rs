//! The app's side of the editor: opening a clicked toast in an editor window, and the toast
//! for a file the editor saved.

use std::time::Instant;

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::App;

impl App {
    /// The toast was clicked: open its image in an editor, starting the editor thread the
    /// first time (and again if it has stopped). If it cannot start, the user is told.
    pub fn on_toast_clicked(&mut self) {
        let clicked = Instant::now();
        let Some(img) = self.toast.take_clicked() else {
            return;
        };
        let warn = crate::config::problem_hook(self.owner);
        for _ in 0..2 {
            if self.editors.is_none() {
                match snapr_editor::Editors::start(self.editor_config.clone()) {
                    Ok(e) => self.editors = Some(e),
                    Err(msg) => return warn(msg),
                }
            }
            if let Some(e) = &self.editors {
                if e.open(img.clone(), clicked) {
                    return;
                }
            }
            // The editor thread has stopped (it reports why itself): try a fresh one once.
            self.editors = None;
        }
        warn("The editor could not open this capture.".to_string());
    }

    /// The editor saved files: show the last one's toast (its window has closed).
    pub fn on_file_saved(&mut self) {
        if let Some((path, img)) = crate::config::take_saved().pop() {
            let mut at = POINT::default();
            // SAFETY: plain query with a valid out pointer.
            let _ = unsafe { GetCursorPos(&mut at) };
            self.toast.show_saved(img, path, at);
        }
    }
}
