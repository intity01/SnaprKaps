//! Pictures on the glass: a clip's first frame, and the countdown's number.

use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows_core::{Interface, Result};
use windows_numerics::{Matrix3x2, Vector2};

use super::{color, Align, Area, Face, Kit, Painter};
use crate::render_init::bitmap_props;

/// `bgra` as a bitmap on `dc`'s device; `None` when the bytes do not fill it.
pub fn picture(dc: &ID2D1DeviceContext, w: u32, h: u32, bgra: &[u8]) -> Option<ID2D1Bitmap1> {
    if w == 0 || h == 0 || bgra.len() < w as usize * h as usize * 4 {
        return None;
    }
    let size = D2D_SIZE_U {
        width: w,
        height: h,
    };
    let props = bitmap_props(D2D1_ALPHA_MODE_IGNORE, D2D1_BITMAP_OPTIONS_NONE);
    // SAFETY: `bgra` holds at least `w * h * 4` bytes, checked above.
    unsafe { dc.CreateBitmap(size, Some(bgra.as_ptr().cast()), w * 4, &props) }.ok()
}

/// Blur and strength of the dark around the number: the first two hold its edge on a white
/// page, the last is the mock-up's soft shadow.
const EDGE: [(f32, f32, f32); 3] = [(0.0, 1.5, 1.0), (0.0, 5.0, 0.8), (6.0, 20.0, 0.35)];

/// `text` in big white digits, in the middle of a `side` x `side` box (logical pixels), with a
/// dark edge so it reads on any picture. Call outside `BeginDraw`.
pub fn digit(
    dc: &ID2D1DeviceContext,
    kit: &Kit,
    text: &str,
    side: f32,
    scale: f32,
) -> Result<ID2D1Bitmap1> {
    let px = (side * scale).ceil().max(1.0) as u32;
    let size = D2D_SIZE_U {
        width: px,
        height: px,
    };
    let props = bitmap_props(D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_BITMAP_OPTIONS_TARGET);
    let whole = Area::new(0.0, 0.0, side, side);
    // SAFETY: own bitmaps on the live context; the old target is put back before returning.
    unsafe {
        let out = dc.CreateBitmap(size, None, 0, &props)?;
        let ink = dc.CreateBitmap(size, None, 0, &props)?;
        let before = dc.GetTarget().ok();
        let write = |c| {
            let p = Painter::new(dc, kit, scale, (0.0, 0.0));
            p.text(text, Face::Digit, Align::Centre, whole, c);
            p.end();
        };
        // Everything that can fail comes before the target changes.
        let mut blurs = Vec::with_capacity(EDGE.len());
        for (_, sigma, _) in EDGE {
            let blur = dc.CreateEffect(&CLSID_D2D1GaussianBlur)?;
            blur.SetInput(0, &ink, true);
            let amount = (sigma * scale).to_ne_bytes();
            blur.SetValue(
                D2D1_GAUSSIANBLUR_PROP_STANDARD_DEVIATION.0 as u32,
                D2D1_PROPERTY_TYPE_UNKNOWN,
                &amount,
            )?;
            blurs.push(blur.cast::<ID2D1Image>()?);
        }
        dc.SetTarget(&ink);
        dc.BeginDraw();
        dc.Clear(Some(&color([0.0; 4])));
        write([0.0, 0.0, 0.0, 1.0]);
        let mut drawn = dc.EndDraw(None, None);
        dc.SetTarget(&out);
        dc.BeginDraw();
        dc.SetTransform(&Matrix3x2::identity());
        dc.Clear(Some(&color([0.0; 4])));
        for ((drop, _, alpha), blur) in EDGE.into_iter().zip(&blurs) {
            let at = Vector2 {
                X: 0.0,
                Y: drop * scale,
            };
            let all = D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: px as f32,
                bottom: px as f32,
            };
            let faint = D2D1_LAYER_PARAMETERS1 {
                contentBounds: all,
                maskTransform: Matrix3x2::identity(),
                opacity: alpha,
                ..Default::default()
            };
            dc.PushLayer(&faint, None);
            dc.DrawImage(
                blur,
                Some(&at),
                None,
                D2D1_INTERPOLATION_MODE_LINEAR,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            );
            dc.PopLayer();
        }
        write([1.0; 4]);
        drawn = drawn.and(dc.EndDraw(None, None));
        dc.SetTarget(before.as_ref());
        drawn?;
        Ok(out)
    }
}

impl Painter<'_> {
    /// `bmp` filling `area` with round corners; what does not fit is cut off evenly.
    pub fn photo(&self, bmp: &ID2D1Bitmap1, area: Area, radius: f32) {
        // SAFETY: plain getter on a live bitmap.
        let size = unsafe { bmp.GetSize() };
        let zoom = (area.w / size.width).max(area.h / size.height);
        let (cx, cy) = area.centre();
        let m = Matrix3x2 {
            M11: zoom,
            M12: 0.0,
            M21: 0.0,
            M22: zoom,
            M31: cx - size.width * zoom / 2.0,
            M32: cy - size.height * zoom / 2.0,
        };
        let how = D2D1_BITMAP_BRUSH_PROPERTIES1 {
            extendModeX: D2D1_EXTEND_MODE_CLAMP,
            extendModeY: D2D1_EXTEND_MODE_CLAMP,
            interpolationMode: D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC,
        };
        let look = D2D1_BRUSH_PROPERTIES {
            opacity: self.alpha,
            transform: m,
        };
        // SAFETY: the caller holds an open drawing block; the bitmap is on this device.
        unsafe {
            if let Ok(brush) = self.dc.CreateBitmapBrush(bmp, Some(&how), Some(&look)) {
                self.dc.FillRoundedRectangle(&area.rounded(radius), &brush);
            }
        }
    }
}
