//! The one road every capture takes: frame it if the frame is on, put it on the clipboard,
//! then auto-save, remember it and show the toast.

use std::rc::Rc;

use snaprkaps_annotate::mask::{cut_away, on_checks};
use snaprkaps_annotate::{png, Image};
use snaprkaps_capture::readback::Mapped;
use snaprkaps_core::image::BgraView;
use snaprkaps_core::{Cut, Rect};
use windows::core::{Error, Result};
use windows::Win32::Foundation::{E_FAIL, POINT};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

use super::App;
use crate::pixels::to_image;

/// What went onto the clipboard.
pub(super) enum Copied {
    /// As captured: written straight from the capture, which is converted afterwards.
    Plain(Mapped),
    /// Cut to a shape, framed, or both; `raw` is the capture itself, which the editor opens
    /// with the same cut.
    Styled { raw: Image, shown: Image, cut: Cut },
}

impl App {
    /// Puts the capture on the clipboard, cut to `cut` and framed when the settings ask for it.
    pub(super) fn put_on_clipboard(&mut self, mapped: Mapped, cut: Cut) -> Result<Copied> {
        if !self.settings.frame.enabled && cut == Cut::Rect {
            copy_view(self.owner, mapped.view())?;
            return Ok(Copied::Plain(mapped));
        }
        let raw = to_image(&mapped)
            .ok_or_else(|| Error::new(E_FAIL, "the captured pixels could not be read"))?;
        let mut shown = raw.clone();
        cut_away(&mut shown, cut);
        let mut warning = None;
        if self.settings.frame.enabled {
            let sys_wp = snaprkaps_editor::desktop_wallpaper_path();
            (shown, warning) =
                self.framer
                    .apply_with_wallpaper(&shown, &self.settings.frame, sys_wp.as_deref());
        }
        if cut == Cut::Rect || shown.is_opaque() {
            copy_view(self.owner, view(&shown))?;
        } else {
            // The PNG keeps what is cut away see-through; the bitmap has white there.
            let png = png::encode(&shown).map_err(|e| Error::new(E_FAIL, e.to_string()))?;
            let white = shown.on_white();
            let whole = Rect::from_size(0, 0, white.width as i32, white.height as i32);
            snaprkaps_clipboard::copy_image_with_png(self.owner, view(&white), whole, &png)?;
        }
        if let Some(message) = warning {
            (crate::config::problem_hook(self.owner))(message);
        }
        Ok(Copied::Styled { raw, shown, cut })
    }

    /// Everything after the clipboard. Auto-save and the thumbnail show the same picture as
    /// the clipboard; "open in editor" gets the capture without its frame.
    pub(super) fn after_copy(&mut self, copied: Copied, region: Option<Rect>) {
        let (raw, shown, cut) = match copied {
            Copied::Plain(mapped) => match to_image(&mapped) {
                Some(raw) => (raw, None, Cut::Rect),
                None => return,
            },
            Copied::Styled { raw, shown, cut } => (raw, Some(shown), cut),
        };
        if let Some(saver) = &self.saver {
            let image = shown.as_ref().unwrap_or(&raw).clone();
            saver.save(image, snaprkaps_editor::default_name(""));
        }
        // A window picture has no screen region: "same region again" keeps the earlier one.
        self.last_region = region.map(|r| (r, cut)).or(self.last_region);
        let raw = Rc::new(raw);
        self.last_image = Some((Rc::clone(&raw), cut));
        let mut at = POINT::default();
        // SAFETY: plain query with a valid out pointer.
        let _ = unsafe { GetCursorPos(&mut at) };
        match shown {
            Some(shown) => self.toast.show_framed(on_checks(shown), raw, at),
            None => self.toast.show(raw, at),
        }
    }
}

fn view(img: &Image) -> BgraView<'_> {
    BgraView {
        data: &img.data,
        width: img.width,
        height: img.height,
        stride: img.width as usize * 4,
    }
}

fn copy_view(owner: windows::Win32::Foundation::HWND, view: BgraView<'_>) -> Result<()> {
    let whole = Rect::from_size(0, 0, view.width as i32, view.height as i32);
    snaprkaps_clipboard::copy_image(owner, view, whole)
}
