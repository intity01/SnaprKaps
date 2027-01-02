//! The app's side of the editor: opening a clicked toast in an editor window, starting the
//! shared editor thread lazily, and showing the toast for files saved by the editor.

use std::rc::Rc;
use std::time::Instant;

use snaprkaps_annotate::{mask::on_checks, Cut, Image};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::App;

impl App {
    pub(super) fn ensure_editors(&mut self) -> Option<snaprkaps_editor::Editors> {
        if self.editors.is_none() {
            match snaprkaps_editor::Editors::start(self.editor_config.clone()) {
                Ok(e) => self.editors = Some(e),
                Err(msg) => {
                    crate::config::problem_hook(self.owner)(msg);
                    return None;
                }
            }
        }
        self.editors.clone()
    }

    pub(super) fn open_image_in_editor(&mut self, (img, cut): (Image, Cut), clicked: Instant) {
        let warn = crate::config::problem_hook(self.owner);
        for _ in 0..2 {
            let Some(e) = self.ensure_editors() else {
                return;
            };
            if e.open(img.clone(), cut, clicked) {
                return;
            }
            self.editors = None;
        }
        warn(
            crate::host::pick(
                "editor เปิดภาพนี้ไม่ได้",
                "The editor could not open this capture.",
            )
            .to_string(),
        );
    }

    /// The toast was clicked: open its image in an editor, starting the editor thread the
    /// first time (and again if it has stopped).
    pub fn on_toast_clicked(&mut self) {
        let clicked = Instant::now();
        let Some(img) = self.toast.take_clicked() else {
            return;
        };
        // The toast shows a cut capture as it was copied; the editor gets all of it, and its cut.
        let cut = match &self.last_image {
            Some((last, cut)) if Rc::ptr_eq(last, &img) => *cut,
            _ => Cut::Rect,
        };
        self.open_image_in_editor((Rc::unwrap_or_clone(img), cut), clicked);
    }

    /// The editor saved files: show the last one's toast (its window has closed).
    pub fn on_file_saved(&mut self) {
        if let Some((path, img)) = crate::config::take_saved().pop() {
            let mut at = POINT::default();
            // SAFETY: plain query with a valid out pointer.
            let _ = unsafe { GetCursorPos(&mut at) };
            let click = self.settings.record.notice_click;
            self.toast.show_saved(on_checks(img), path, at, click);
        }
    }
}
