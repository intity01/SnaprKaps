//! Where a captured frame goes: into the caller's buffer, or onto the graphics card to be turned
//! into NV12 there.

use windows::Graphics::Capture::Direct3D11CaptureFrame;
use windows::Graphics::SizeInt32;
use windows::Win32::Graphics::Direct3D11::{ID3D11Texture2D, D3D11_TEXTURE2D_DESC};
use windows::Win32::System::WinRT::Direct3D11::IDirect3DDxgiInterfaceAccess;
use windows_core::Interface;

use super::d3d::{create_staging, readback_box};
use super::{CaptureSource, Held};
use crate::nv12_gpu::Nv12Gpu;
use crate::scale::fit_bgra_letterbox;

impl CaptureSource {
    /// From now on frames stay on the graphics card until [`Self::nv12`] or [`Self::fetch`] asks
    /// for them. Where the card cannot do it, nothing changes.
    pub fn convert_on_card(&mut self) {
        self.convert = Nv12Gpu::new(&self.gpu, self.width, self.height).ok();
    }

    /// The newest picture as NV12, made by the graphics card. `false` = not possible; use
    /// [`Self::fetch`] and convert it here.
    pub fn nv12(&self, out: &mut Vec<u8>) -> bool {
        self.held != Held::Buffer
            && self
                .convert
                .as_ref()
                .is_some_and(|c| c.convert(out).is_ok())
    }

    /// Makes sure the newest picture is in `out_bgra`, the buffer given to every poll.
    pub fn fetch(&mut self, out_bgra: &mut [u8]) -> Result<(), String> {
        let (Held::Card, Some(convert)) = (self.held, &self.convert) else {
            return Ok(());
        };
        let picture = convert.picture().clone();
        let (w, h) = (self.width, self.height);
        self.ensure_staging(w, h)?;
        readback_box(
            &self.gpu,
            &self.staging,
            &picture,
            0,
            0,
            w,
            h,
            w,
            h,
            out_bgra,
        )?;
        if self.window_hwnd.is_some() {
            self.paint_pointer(out_bgra);
        }
        self.held = Held::Both;
        Ok(())
    }

    fn keep_on_card(&mut self, frame: &ID3D11Texture2D) -> bool {
        let Some(convert) = &self.convert else {
            return false;
        };
        convert.keep(frame, self.crop_x, self.crop_y);
        self.held = Held::Card;
        true
    }

    fn ensure_staging(&mut self, w: u32, h: u32) -> Result<(), String> {
        if self.staging_w != w || self.staging_h != h {
            self.staging = create_staging(&self.gpu, w, h)?;
            self.staging_w = w;
            self.staging_h = h;
        }
        Ok(())
    }

    pub(super) fn copy_frame_to_buf(
        &mut self,
        frame: &Direct3D11CaptureFrame,
        content: SizeInt32,
        out_bgra: &mut [u8],
    ) -> Result<(), String> {
        let access: IDirect3DDxgiInterfaceAccess = frame
            .Surface()
            .and_then(|s| s.cast())
            .map_err(|e| format!("surface cast: {e}"))?;
        // SAFETY: surface belongs to `self.gpu.device`.
        let src_tex: ID3D11Texture2D =
            unsafe { access.GetInterface() }.map_err(|e| format!("GetInterface: {e}"))?;
        let mut held = D3D11_TEXTURE2D_DESC::default();
        // SAFETY: querying live texture dimensions.
        unsafe { src_tex.GetDesc(&mut held) };
        self.held = Held::Buffer;

        if self.window_hwnd.is_some() {
            let valid_w = (content.Width.max(0) as u32).min(held.Width);
            let valid_h = (content.Height.max(0) as u32).min(held.Height);
            if valid_w == 0 || valid_h == 0 {
                return Ok(());
            }
            // Videos have even sizes: an odd window loses its last row or column. Scaling it to
            // fit instead would blur all of it.
            let same = (valid_w & !1, valid_h & !1) == (self.width, self.height);
            self.shown_content = if same {
                (self.width, self.height)
            } else {
                (valid_w, valid_h)
            };
            if same && self.keep_on_card(&src_tex) {
                return Ok(());
            }
            self.ensure_staging(valid_w, valid_h)?;
            // The pointer goes over a copy of this, see source_window.rs.
            self.clean
                .resize(self.width as usize * self.height as usize * 4, 0);
            if same {
                return readback_box(
                    &self.gpu,
                    &self.staging,
                    &src_tex,
                    0,
                    0,
                    self.width,
                    self.height,
                    self.width,
                    self.height,
                    &mut self.clean,
                );
            }
            let need = valid_w as usize * valid_h as usize * 4;
            if self.src_scratch.len() != need {
                self.src_scratch.resize(need, 0);
            }
            readback_box(
                &self.gpu,
                &self.staging,
                &src_tex,
                0,
                0,
                valid_w,
                valid_h,
                valid_w,
                valid_h,
                &mut self.src_scratch,
            )?;
            fit_bgra_letterbox(
                &self.src_scratch,
                valid_w,
                valid_h,
                &mut self.clean,
                self.width,
                self.height,
            );
            return Ok(());
        }

        let avail_w = held.Width.saturating_sub(self.crop_x);
        let avail_h = held.Height.saturating_sub(self.crop_y);
        let copy_w = self.width.min(avail_w);
        let copy_h = self.height.min(avail_h);
        if (copy_w, copy_h) == (self.width, self.height) && self.keep_on_card(&src_tex) {
            return Ok(());
        }
        readback_box(
            &self.gpu,
            &self.staging,
            &src_tex,
            self.crop_x,
            self.crop_y,
            copy_w,
            copy_h,
            self.width,
            self.height,
            out_bgra,
        )
    }
}
