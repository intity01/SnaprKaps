//! One piece of glass: its fill with the inner light and shade, its rim, and the light under
//! the pointer. Each is painted once as a single shape, so no part shows brighter than meant.

use snaprkaps_core::glass::{self, falloff, Rgba};
use windows::Win32::Graphics::Direct2D::*;
use windows_numerics::Vector2;

use super::{Area, Painter};

impl Painter<'_> {
    /// The glass over whatever is already there; `solid` (0 to 1) closes it.
    pub fn plate(&self, area: Area, radius: f32, solid: f32) {
        self.fill_down(area, radius, &glass::plate_stops(area.h, solid));
        let (a, b) = glass::gradient_line(area.w, area.h, 160.0);
        let (a, b) = ((area.x + a.0, area.y + a.1), (area.x + b.0, area.y + b.1));
        if let Ok(brush) = self.gradient(a, b, &glass::RIM) {
            let r = area.inset(0.5).rounded(radius - 0.5);
            // SAFETY: the caller holds an open drawing block.
            unsafe { self.dc.DrawRoundedRectangle(&r, &brush, 1.0, None) };
        }
    }

    /// The rim lights up around the pointer.
    pub fn rim_light(&self, area: Area, radius: f32, at: (f32, f32), strength: f32) {
        if strength <= 0.0 {
            return;
        }
        let light = [
            (0.0, [1.0, 1.0, 1.0, 0.85 * strength]),
            (1.0, [1.0, 1.0, 1.0, 0.0]),
        ];
        let Ok(stops) = self.stops(&light) else {
            return;
        };
        let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
            center: Vector2 { X: at.0, Y: at.1 },
            gradientOriginOffset: Vector2 { X: 0.0, Y: 0.0 },
            radiusX: 90.0,
            radiusY: 90.0,
        };
        let r = area.inset(0.75).rounded(radius - 0.75);
        // SAFETY: the caller holds an open drawing block.
        unsafe {
            if let Ok(brush) = self.dc.CreateRadialGradientBrush(&props, None, &stops) {
                self.dc.DrawRoundedRectangle(&r, &brush, 1.5, None);
            }
        }
    }

    /// A small soft shadow around (never under) a raised part: rings, stronger below when the
    /// shadow falls `drop` px down.
    pub(crate) fn ring_shadow(&self, area: Area, radius: f32, drop: f32, sigma: f32, alpha: f32) {
        let reach = (sigma * 2.2 + drop).ceil() as usize;
        for i in 0..reach {
            let d = i as f32 + 0.5;
            let at = |shift: f32| -> Rgba { [0.0, 0.0, 0.0, alpha * falloff(d + shift, sigma)] };
            let ring = area.inset(-d);
            let ends = [(0.0, at(drop)), (0.5, at(0.0)), (1.0, at(-drop))];
            let (from, to) = ((0.0, ring.y), (0.0, ring.y + ring.h));
            if let Ok(brush) = self.gradient(from, to, &ends) {
                let r = ring.rounded(radius + d);
                // SAFETY: the caller holds an open drawing block.
                unsafe { self.dc.DrawRoundedRectangle(&r, &brush, 1.0, None) };
            }
        }
    }
}
