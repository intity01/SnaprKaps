//! The frozen picture behind a plate, blurred once as the mock-up's `backdrop-filter` does it.

use snaprkaps_core::glass::{tone_matrix, BLUR};
use snaprkaps_core::Rect;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_core::{Interface, Result};
use windows_numerics::{Matrix3x2, Vector2};

use super::{color, Area, Painter};
use crate::render_init::bitmap_props;

#[derive(Default)]
pub struct Backdrop {
    made: Option<(Rect, f32, ID2D1Bitmap1)>,
}

impl Backdrop {
    /// Forgets the picture; call when what is behind has changed.
    pub fn clear(&mut self) {
        self.made = None;
    }

    pub fn ready(&self) -> bool {
        self.made.is_some()
    }

    /// Blurs the part of `picture` inside `region` (pixels of the picture), as it looks under a
    /// black veil of `dim`. Does nothing when that part is already there. Call outside
    /// `BeginDraw`; the target is put back.
    pub fn prepare(
        &mut self,
        dc: &ID2D1DeviceContext,
        picture: &ID2D1Bitmap1,
        region: Rect,
        scale: f32,
        dim: f32,
    ) -> Result<()> {
        if matches!(&self.made, Some((r, s, _)) if *r == region && *s == scale) {
            return Ok(());
        }
        let size = D2D_SIZE_U {
            width: region.width().max(1) as u32,
            height: region.height().max(1) as u32,
        };
        let props = bitmap_props(D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BITMAP_OPTIONS_TARGET);
        // SAFETY: own bitmap on the live context; the old target is put back before returning.
        unsafe {
            let out = dc.CreateBitmap(size, None, 0, &props)?;
            let blur = dc.CreateEffect(&CLSID_D2D1GaussianBlur)?;
            blur.SetInput(0, picture, true);
            blur.SetValue(
                D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
                D2D1_PROPERTY_TYPE_UNKNOWN,
                &(BLUR * scale).to_ne_bytes(),
            )?;
            // Near the edge of the screen there is nothing to take from outside it.
            blur.SetValue(
                D2D1_GAUSSIANBLUR_PROP_BORDER_MODE.0 as u32,
                D2D1_PROPERTY_TYPE_UNKNOWN,
                &D2D1_BORDER_MODE_HARD.0.to_ne_bytes(),
            )?;
            let tone = dc.CreateEffect(&CLSID_D2D1ColorMatrix)?;
            tone.SetInput(0, &blur.GetOutput()?, true);
            let matrix: Vec<u8> = matrix(1.0 - dim)
                .iter()
                .flat_map(|v| v.to_ne_bytes())
                .collect();
            tone.SetValue(
                D2D1_COLORMATRIX_PROP_COLOR_MATRIX.0 as u32,
                D2D1_PROPERTY_TYPE_UNKNOWN,
                &matrix,
            )?;
            tone.SetValue(
                D2D1_COLORMATRIX_PROP_CLAMP_OUTPUT.0 as u32,
                D2D1_PROPERTY_TYPE_UNKNOWN,
                &1i32.to_ne_bytes(),
            )?;
            let before = dc.GetTarget().ok();
            dc.SetTransform(&Matrix3x2::identity());
            dc.SetTarget(&out);
            dc.BeginDraw();
            dc.Clear(Some(&color([0.0, 0.0, 0.0, 1.0])));
            let at = Vector2 {
                X: -region.left as f32,
                Y: -region.top as f32,
            };
            dc.DrawImage(
                &tone.cast::<ID2D1Image>()?,
                Some(&at),
                None,
                D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            );
            let drawn = dc.EndDraw(None, None);
            dc.SetTarget(before.as_ref());
            drawn?;
            self.made = Some((region, scale, out));
        }
        Ok(())
    }

    /// Puts the blurred picture under a plate at `area`. `region` is where the prepared part
    /// sits in the painter's logical pixels.
    pub fn draw(&self, p: &Painter<'_>, region: Area, area: Area, radius: f32) {
        let Some((_, _, bmp)) = &self.made else {
            return;
        };
        let props = D2D1_BITMAP_BRUSH_PROPERTIES1 {
            extendModeX: D2D1_EXTEND_MODE_CLAMP,
            extendModeY: D2D1_EXTEND_MODE_CLAMP,
            interpolationMode: D2D1_INTERPOLATION_MODE_LINEAR,
        };
        let brush_at = D2D1_BRUSH_PROPERTIES {
            opacity: p.alpha,
            transform: Matrix3x2 {
                M11: 1.0 / p.scale,
                M12: 0.0,
                M21: 0.0,
                M22: 1.0 / p.scale,
                M31: region.x,
                M32: region.y,
            },
        };
        // SAFETY: the caller holds an open drawing block; the bitmap is on this device.
        unsafe {
            if let Ok(brush) = p.dc.CreateBitmapBrush(bmp, Some(&props), Some(&brush_at)) {
                p.dc.FillRoundedRectangle(&area.rounded(radius), &brush);
            }
        }
    }
}

/// [`tone_matrix`] in Direct2D's order (inputs are rows), after a veil that leaves `light`.
fn matrix(light: f32) -> [f32; 20] {
    let m = tone_matrix();
    let mut out = [0.0; 20];
    for (input, output) in (0..3).flat_map(|i| (0..3).map(move |o| (i, o))) {
        out[input * 4 + output] = m[output][input] * light;
    }
    out[15] = 1.0;
    out
}
