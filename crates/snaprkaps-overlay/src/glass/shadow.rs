//! The big soft shadow around a plate, made once and kept until the plates change.

use snaprkaps_core::glass::SHADOW_ROOM;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_core::{Interface, Result};
use windows_numerics::{Matrix3x2, Vector2};

use super::{color, Area};
use crate::render_init::bitmap_props;

/// Offset down, blur and strength of each layer, and how much smaller its caster is.
const LAYERS: [(f32, f32, f32, f32); 3] = [
    (1.0, 1.0, 0.4, 0.0),
    (8.0, 9.0, 0.24, 0.0),
    (26.0, 27.0, 0.42, 8.0),
];

/// Plates with their corner radius, in logical pixels.
type Plates = Vec<(Area, f32)>;

#[derive(Default)]
pub struct Shadow {
    made: Option<(Plates, f32, ID2D1Bitmap1, Area)>,
}

impl Shadow {
    /// The last shadow made and the box to draw it into.
    pub fn made(&self) -> Option<(&ID2D1Bitmap1, Area)> {
        self.made.as_ref().map(|(_, _, bmp, area)| (bmp, *area))
    }

    /// The shadow of `plates` and the box (logical pixels) to draw it into; made anew only when
    /// the plates or the scaling changed. Call outside `BeginDraw`; the target is put back.
    pub fn get(
        &mut self,
        dc: &ID2D1DeviceContext,
        plates: &[(Area, f32)],
        scale: f32,
    ) -> Result<(ID2D1Bitmap1, Area)> {
        if let Some((p, s, bmp, area)) = &self.made {
            if p == plates && *s == scale {
                return Ok((bmp.clone(), *area));
            }
        }
        let (bmp, area) = make(dc, plates, scale)?;
        self.made = Some((plates.to_vec(), scale, bmp.clone(), area));
        Ok((bmp, area))
    }
}

fn around(plates: &[(Area, f32)]) -> Area {
    let mut it = plates.iter().map(|(a, _)| a.rect());
    let first = it.next().unwrap_or_default();
    let u = it.fold(first, |u, r| D2D_RECT_F {
        left: u.left.min(r.left),
        top: u.top.min(r.top),
        right: u.right.max(r.right),
        bottom: u.bottom.max(r.bottom),
    });
    Area::new(u.left, u.top, u.right - u.left, u.bottom - u.top).inset(-SHADOW_ROOM)
}

fn make(
    dc: &ID2D1DeviceContext,
    plates: &[(Area, f32)],
    scale: f32,
) -> Result<(ID2D1Bitmap1, Area)> {
    let area = around(plates);
    let px = |v: f32| (v * scale).ceil().max(1.0) as u32;
    let size = D2D_SIZE_U {
        width: px(area.w),
        height: px(area.h),
    };
    let props = bitmap_props(D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BITMAP_OPTIONS_TARGET);
    // Boxes in the bitmap's own pixels.
    let shape = |a: &Area, r: f32, dy: f32| {
        Area::new(
            (a.x - area.x) * scale,
            (a.y - area.y + dy) * scale,
            a.w * scale,
            a.h * scale,
        )
        .rounded(r * scale)
    };
    // SAFETY: own bitmaps on the live context; the old target is put back before returning.
    unsafe {
        let out = dc.CreateBitmap(size, None, 0, &props)?;
        let caster = dc.CreateBitmap(size, None, 0, &props)?;
        let black = dc.CreateSolidColorBrush(&color([0.0, 0.0, 0.0, 1.0]), None)?;
        let clear = color([0.0; 4]);
        let hole = dc.CreateSolidColorBrush(&clear, None)?;
        // Everything that can fail comes before the target changes.
        let mut blurs = Vec::with_capacity(LAYERS.len());
        for (_, sigma, ..) in LAYERS {
            let blur = dc.CreateEffect(&CLSID_D2D1GaussianBlur)?;
            blur.SetInput(0, &caster, true);
            let amount = (sigma * scale).to_ne_bytes();
            blur.SetValue(
                D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
                D2D1_PROPERTY_TYPE_UNKNOWN,
                &amount,
            )?;
            blurs.push(blur.cast::<ID2D1Image>()?);
        }
        let before = dc.GetTarget().ok();
        dc.SetTransform(&Matrix3x2::identity());
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        let mut drawn = Ok(());
        for (i, ((dy, _, alpha, spread), blur)) in LAYERS.into_iter().zip(&blurs).enumerate() {
            dc.SetTarget(&caster);
            dc.BeginDraw();
            dc.Clear(Some(&clear));
            black.SetOpacity(alpha);
            for (a, r) in plates {
                dc.FillRoundedRectangle(&shape(&a.inset(spread), r - spread, dy), &black);
            }
            drawn = drawn.and(dc.EndDraw(None, None));
            dc.SetTarget(&out);
            dc.BeginDraw();
            if i == 0 {
                dc.Clear(Some(&clear));
            }
            let at = Vector2 { X: 0.0, Y: 0.0 };
            dc.DrawImage(
                blur,
                Some(&at),
                None,
                D2D1_INTERPOLATION_MODE_LINEAR,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            );
            drawn = drawn.and(dc.EndDraw(None, None));
        }
        // As in the mock-up, nothing falls under the glass itself.
        dc.BeginDraw();
        dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_COPY);
        for (a, r) in plates {
            dc.FillRoundedRectangle(&shape(a, *r, 0.0), &hole);
        }
        dc.SetPrimitiveBlend(D2D1_PRIMITIVE_BLEND_SOURCE_OVER);
        drawn = drawn.and(dc.EndDraw(None, None));
        dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        dc.SetTarget(before.as_ref());
        drawn?;
        Ok((out, area))
    }
}

#[cfg(test)]
mod tests {
    use super::super::bench::Bench;
    use super::*;

    #[test]
    fn glass_look_shadow_falls_around_the_glass_and_never_on_it() {
        let bench = Bench::new(400, 300);
        let glass = Area::new(100.0, 100.0, 200.0, 56.0);
        let mut shadow = Shadow::default();
        let made = shadow.get(&bench.dc, &[(glass, 28.0)], 1.0);
        let (bmp, at) = made.expect("shadow");
        let white = vec![255u8; 400 * 300 * 4];
        let page = bench.picture(&white);
        bench.draw(|dc| {
            // SAFETY: live context between BeginDraw and EndDraw.
            unsafe {
                dc.DrawBitmap(&page, None, 1.0, D2D1_INTERPOLATION_MODE_LINEAR, None, None);
                let to = at.rect();
                dc.DrawBitmap(
                    &bmp,
                    Some(&to),
                    1.0,
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    None,
                    None,
                );
            }
        });
        let px = bench.pixels();
        let light = |x: usize, y: usize| px[(y * 400 + x) * 4];
        for (x, y) in [(200, 102), (200, 128), (200, 153), (104, 128), (296, 128)] {
            assert_eq!(light(x, y), 255, "{x},{y} is glass");
        }
        assert!(light(200, 165) < 200, "{}", light(200, 165));
    }
}
