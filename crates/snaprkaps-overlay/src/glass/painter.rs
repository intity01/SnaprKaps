//! Puts shapes, icons and text down in logical pixels inside an open `BeginDraw` block.

use snaprkaps_core::glass::Rgba;
use snaprkaps_core::glass_icon::Icon;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::DWRITE_MEASURING_MODE_NATURAL;
use windows_numerics::{Matrix3x2, Vector2};

use super::{color, Align, Area, Face, Kit};

pub struct Painter<'a> {
    pub(crate) dc: &'a ID2D1DeviceContext,
    pub(crate) kit: &'a Kit,
    pub(crate) scale: f32,
    origin: (f32, f32),
    /// Strength of everything drawn, for fades.
    pub alpha: f32,
}

impl<'a> Painter<'a> {
    /// Logical (0, 0) lands on `origin`, given in pixels of the target. Call [`Painter::end`]
    /// before drawing anything else on `dc`.
    pub fn new(dc: &'a ID2D1DeviceContext, kit: &'a Kit, scale: f32, origin: (f32, f32)) -> Self {
        // SAFETY: state changes on a live device context.
        unsafe {
            dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
        }
        let p = Self {
            dc,
            kit,
            scale,
            origin,
            alpha: 1.0,
        };
        p.transform((0.0, 0.0), 1.0);
        p
    }

    /// Puts the device context back to plain pixels.
    pub fn end(self) {
        // SAFETY: state changes on a live device context.
        unsafe {
            self.dc.SetTransform(&Matrix3x2::identity());
            self.dc.SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        }
    }

    fn transform(&self, (cx, cy): (f32, f32), zoom: f32) {
        let s = self.scale * zoom;
        let m = Matrix3x2 {
            M11: s,
            M12: 0.0,
            M21: 0.0,
            M22: s,
            M31: self.origin.0 + (cx - cx * zoom) * self.scale,
            M32: self.origin.1 + (cy - cy * zoom) * self.scale,
        };
        // SAFETY: state change on a live device context.
        unsafe { self.dc.SetTransform(&m) };
    }

    /// Draws `body` grown or shrunk about `centre`, as a held button is.
    pub fn zoomed(&self, centre: (f32, f32), zoom: f32, body: impl FnOnce(&Self)) {
        self.transform(centre, zoom);
        body(self);
        self.transform((0.0, 0.0), 1.0);
    }

    /// Draws `body` only where `area` is.
    pub fn clipped(&self, area: Area, body: impl FnOnce(&Self)) {
        // SAFETY: push and pop are paired inside the caller's drawing block.
        unsafe {
            self.dc
                .PushAxisAlignedClip(&area.rect(), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }
        body(self);
        // SAFETY: as above.
        unsafe { self.dc.PopAxisAlignedClip() };
    }

    pub(crate) fn ink(&self, c: Rgba) -> &ID2D1SolidColorBrush {
        let c = [c[0], c[1], c[2], c[3] * self.alpha];
        // SAFETY: plain state change; the brush is used only on this thread.
        unsafe { self.kit.brush.SetColor(&color(c)) };
        &self.kit.brush
    }

    pub fn fill(&self, area: Area, radius: f32, c: Rgba) {
        let brush = self.ink(c);
        // SAFETY: the caller holds an open drawing block.
        unsafe { self.dc.FillRoundedRectangle(&area.rounded(radius), brush) };
    }

    /// A line of `width` just inside the edge of `area`.
    pub fn frame(&self, area: Area, radius: f32, width: f32, c: Rgba) {
        let brush = self.ink(c);
        let r = area.inset(width / 2.0).rounded(radius - width / 2.0);
        // SAFETY: the caller holds an open drawing block.
        unsafe { self.dc.DrawRoundedRectangle(&r, brush, width, None) };
    }

    /// A gradient from point `a` to point `b`.
    pub(crate) fn gradient(
        &self,
        a: (f32, f32),
        b: (f32, f32),
        stops: &[(f32, Rgba)],
    ) -> windows_core::Result<ID2D1LinearGradientBrush> {
        let stops = self.stops(stops)?;
        let at = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
            startPoint: Vector2 { X: a.0, Y: a.1 },
            endPoint: Vector2 { X: b.0, Y: b.1 },
        };
        // SAFETY: live device context and stop collection.
        unsafe { self.dc.CreateLinearGradientBrush(&at, None, &stops) }
    }

    pub(crate) fn stops(
        &self,
        stops: &[(f32, Rgba)],
    ) -> windows_core::Result<ID2D1GradientStopCollection> {
        let stops: Vec<D2D1_GRADIENT_STOP> = stops
            .iter()
            .map(|&(position, [r, g, b, a])| D2D1_GRADIENT_STOP {
                position,
                color: color([r, g, b, a * self.alpha]),
            })
            .collect();
        // SAFETY: the slice lives through the call.
        unsafe {
            let rt: &ID2D1RenderTarget = self.dc;
            rt.CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
        }
    }

    /// Fills with a top-to-bottom gradient.
    pub fn fill_down(&self, area: Area, radius: f32, stops: &[(f32, Rgba)]) {
        let (from, to) = ((0.0, area.y), (0.0, area.y + area.h));
        if let Ok(brush) = self.gradient(from, to, stops) {
            // SAFETY: the caller holds an open drawing block.
            unsafe { self.dc.FillRoundedRectangle(&area.rounded(radius), &brush) };
        }
    }

    pub fn dot(&self, centre: (f32, f32), radius: f32, c: Rgba) {
        let area = Area::new(
            centre.0 - radius,
            centre.1 - radius,
            radius * 2.0,
            radius * 2.0,
        );
        self.fill(area, radius, c);
    }

    /// The icon, `size` logical pixels wide, in the middle of `area`.
    pub fn icon(&self, icon: Icon, area: Area, size: f32, c: Rgba) {
        let Some(shape) = self.kit.icon(icon) else {
            return;
        };
        let zoom = size / 20.0;
        let at = area.middle(size, size);
        let mut before = Matrix3x2::identity();
        let brush = self.ink(c);
        // SAFETY: the caller holds an open drawing block; the transform is put back.
        unsafe {
            self.dc.GetTransform(&mut before);
            let m = Matrix3x2 {
                M11: zoom,
                M12: 0.0,
                M21: 0.0,
                M22: zoom,
                M31: at.x,
                M32: at.y,
            };
            self.dc.SetTransform(&(m * before));
            self.dc.DrawGeometry(shape, brush, 1.5, None);
            self.dc.SetTransform(&before);
        }
    }

    pub fn text(&self, s: &str, face: Face, align: Align, area: Area, c: Rgba) {
        let Some(format) = self.kit.face(face, align) else {
            return;
        };
        let utf16: Vec<u16> = s.encode_utf16().collect();
        let brush = self.ink(c);
        // SAFETY: the caller holds an open drawing block; the text outlives the call.
        unsafe {
            self.dc.DrawText(
                &utf16,
                format,
                &area.rect(),
                brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
    }

    /// A picture stretched over `area`.
    pub fn picture(&self, bmp: &ID2D1Bitmap1, area: Area, sharp: bool) {
        let how = if sharp {
            D2D1_INTERPOLATION_MODE_NEAREST_NEIGHBOR
        } else {
            D2D1_INTERPOLATION_MODE_HIGH_QUALITY_CUBIC
        };
        // SAFETY: the caller holds an open drawing block; the bitmap is on this device.
        unsafe {
            self.dc
                .DrawBitmap(bmp, Some(&area.rect()), self.alpha, how, None, None);
        }
    }

    /// Everything drawn by `body` fades together.
    pub fn faded(&self, alpha: f32, body: impl FnOnce(&Self)) {
        if alpha >= 1.0 {
            return body(self);
        }
        if alpha <= 0.0 {
            return;
        }
        let params = D2D1_LAYER_PARAMETERS1 {
            contentBounds: D2D_RECT_F {
                left: f32::NEG_INFINITY,
                top: f32::NEG_INFINITY,
                right: f32::INFINITY,
                bottom: f32::INFINITY,
            },
            geometricMask: std::mem::ManuallyDrop::new(None),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: alpha,
            opacityBrush: std::mem::ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        // SAFETY: push and pop are paired inside the caller's drawing block.
        unsafe { self.dc.PushLayer(&params, None) };
        body(self);
        // SAFETY: as above.
        unsafe { self.dc.PopLayer() };
    }
}
