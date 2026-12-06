//! The one road every capture takes: frame it if the frame is on, put it on the clipboard,
//! then auto-save, remember it and show the toast.

use std::rc::Rc;

use snaprkaps_annotate::Image;
use snaprkaps_capture::readback::Mapped;
use snaprkaps_core::image::BgraView;
use snaprkaps_core::Rect;
use windows::core::{Error, Result};
use windows::Win32::Foundation::{E_FAIL, POINT};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::App;
use crate::pixels::to_image;

/// What went onto the clipboard.
pub(super) enum Copied {
    /// Without a frame: written straight from the capture, which is converted afterwards.
    Plain(Mapped),
    /// With the frame; `raw` is the capture itself, which the editor opens.
    Framed { raw: Image, framed: Image },
}

impl App {
    /// Puts the capture on the clipboard, framed when the settings ask for it.
    pub(super) fn put_on_clipboard(&mut self, mapped: Mapped) -> Result<Copied> {
        if !self.settings.frame.enabled {
            copy_view(self.owner, mapped.view())?;
            return Ok(Copied::Plain(mapped));
        }
        let raw = to_image(&mapped)
            .ok_or_else(|| Error::new(E_FAIL, "the captured pixels could not be read"))?;
        let sys_wp = snaprkaps_editor::desktop_wallpaper_path();
        let (framed, warning) =
            self.framer
                .apply_with_wallpaper(&raw, &self.settings.frame, sys_wp.as_deref());
        copy_view(
            self.owner,
            BgraView {
                data: &framed.data,
                width: framed.width,
                height: framed.height,
                stride: framed.width as usize * 4,
            },
        )?;
        if let Some(message) = warning {
            (crate::config::problem_hook(self.owner))(message);
        }
        Ok(Copied::Framed { raw, framed })
    }

    /// Everything after the clipboard. Auto-save and the thumbnail show the same picture as
    /// the clipboard; "open in editor" gets the capture without its frame.
    pub(super) fn after_copy(&mut self, copied: Copied, region: Option<Rect>) {
        let (raw, framed) = match copied {
            Copied::Plain(mapped) => match to_image(&mapped) {
                Some(raw) => (raw, None),
                None => return,
            },
            Copied::Framed { raw, framed } => (raw, Some(framed)),
        };
        if let Some(saver) = &self.saver {
            let image = framed.as_ref().unwrap_or(&raw).clone();
            saver.save(image, snaprkaps_editor::default_name(""));
        }
        // A window picture has no screen region: "same region again" keeps the earlier one.
        self.last_region = region.or(self.last_region);
        let raw = Rc::new(raw);
        self.last_image = Some(Rc::clone(&raw));
        let mut at = POINT::default();
        // SAFETY: plain query with a valid out pointer.
        let _ = unsafe { GetCursorPos(&mut at) };
        match framed {
            Some(framed) => self.toast.show_framed(framed, raw, at),
            None => self.toast.show(raw, at),
        }
    }
}

fn copy_view(owner: windows::Win32::Foundation::HWND, view: BgraView<'_>) -> Result<()> {
    let whole = Rect::from_size(0, 0, view.width as i32, view.height as i32);
    snaprkaps_clipboard::copy_image(owner, view, whole)
}
