//! One window's content: the blurred desktop in a rounded shape, and a drawing over it.

use windows::core::{Interface, Result};
use windows::Foundation::Size;
use windows::Graphics::DirectX::{DirectXAlphaMode, DirectXPixelFormat};
use windows::Win32::Foundation::{HWND, POINT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{ID2D1DeviceContext, D2D1_ANTIALIAS_MODE_ALIASED};
use windows::Win32::System::WinRT::Composition::ICompositionDrawingSurfaceInterop;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{
    CompositionDrawingSurface, CompositionRoundedRectangleGeometry, ContainerVisual, SpriteVisual,
};
use windows_numerics::{Matrix3x2, Vector2, Vector3};

use super::Stage;
use crate::glass::Painter;

/// Drawn content is `size` pixels, centred in its window and touching the window's top edge, so
/// the window may grow and shrink around it without a redraw.
pub struct Pane {
    _target: DesktopWindowTarget,
    root: ContainerVisual,
    blur: Option<(SpriteVisual, CompositionRoundedRectangleGeometry)>,
    front: SpriteVisual,
    surface: CompositionDrawingSurface,
    size: (i32, i32),
}

fn vec2((x, y): (f32, f32)) -> Vector2 {
    Vector2 { X: x, Y: y }
}

impl Stage {
    /// Content for `hwnd`. With `glass`, the desktop shows blurred behind [`Pane::shape`]; if
    /// this Windows cannot, [`Pane::is_glass`] says so.
    pub fn pane(&self, hwnd: HWND, size: (i32, i32), glass: bool) -> Result<Pane> {
        let target = self.target(hwnd)?;
        let root = self.compositor.CreateContainerVisual()?;
        root.SetRelativeSizeAdjustment(vec2((1.0, 1.0)))?;
        target.SetRoot(&root)?;
        let centre = Vector3 {
            X: 0.5,
            Y: 0.0,
            Z: 0.0,
        };
        let sprite = || -> Result<SpriteVisual> {
            let v = self.compositor.CreateSpriteVisual()?;
            v.SetRelativeOffsetAdjustment(centre)?;
            v.SetAnchorPoint(vec2((0.5, 0.0)))?;
            root.Children()?.InsertAtTop(&v)?;
            Ok(v)
        };
        let blur = if glass {
            self.behind(hwnd).and_then(|brush| {
                let v = sprite()?;
                v.SetBrush(&brush)?;
                let shape = self.compositor.CreateRoundedRectangleGeometry()?;
                v.SetClip(&self.compositor.CreateGeometricClipWithGeometry(&shape)?)?;
                Ok((v, shape))
            })
        } else {
            Err(windows::Win32::Foundation::E_NOTIMPL.into())
        };
        let front = sprite()?;
        let surface = self.device.CreateDrawingSurface(
            Size {
                Width: size.0.max(1) as f32,
                Height: size.1.max(1) as f32,
            },
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            DirectXAlphaMode::Premultiplied,
        )?;
        let brush = self.compositor.CreateSurfaceBrushWithSurface(&surface)?;
        front.SetBrush(&brush)?;
        front.SetSize(vec2((size.0 as f32, size.1 as f32)))?;
        Ok(Pane {
            _target: target,
            root,
            blur: blur.ok(),
            front,
            surface,
            size,
        })
    }
}

impl Pane {
    pub fn is_glass(&self) -> bool {
        self.blur.is_some()
    }

    pub fn size(&self) -> (i32, i32) {
        self.size
    }

    /// Makes room for another content size. Draw again afterwards.
    pub fn resize(&mut self, size: (i32, i32)) -> Result<()> {
        if size == self.size {
            return Ok(());
        }
        let interop: ICompositionDrawingSurfaceInterop = self.surface.cast()?;
        let (cx, cy) = (size.0.max(1), size.1.max(1));
        // SAFETY: no drawing is open on the surface.
        unsafe { interop.Resize(SIZE { cx, cy }) }?;
        self.front.SetSize(vec2((cx as f32, cy as f32)))?;
        self.size = size;
        Ok(())
    }

    /// Where the blurred desktop shows, in pixels: centred, from the window's top edge.
    pub fn shape(&self, w: f32, h: f32, radius: f32) -> Result<()> {
        if let Some((sprite, shape)) = &self.blur {
            sprite.SetSize(vec2((w, h)))?;
            shape.SetSize(vec2((w, h)))?;
            shape.SetCornerRadius(vec2((radius, radius)))?;
        }
        Ok(())
    }

    /// How strong everything shows, and how large: `zoom` grows from the point `about`, in
    /// pixels of the window. Costs no drawing.
    pub fn appear(&self, alpha: f32, zoom: f32, about: (f32, f32)) -> Result<()> {
        if let Some((sprite, _)) = &self.blur {
            sprite.SetOpacity(alpha)?;
        }
        self.front.SetOpacity(alpha)?;
        self.root.SetCenterPoint(Vector3 {
            X: about.0,
            Y: about.1,
            Z: 0.0,
        })?;
        self.root.SetScale(Vector3 {
            X: zoom,
            Y: zoom,
            Z: 1.0,
        })
    }

    /// Replaces the drawing. The painter's (0, 0) is the content's top left corner.
    pub fn draw(&self, stage: &Stage, scale: f32, body: impl FnOnce(&Painter<'_>)) -> Result<()> {
        let interop: ICompositionDrawingSurfaceInterop = self.surface.cast()?;
        let mut at = POINT::default();
        // SAFETY: one drawing block, always closed; the surface lies somewhere in a bigger
        // picture, so everything is moved by `at` and cut to this surface.
        unsafe {
            let dc: ID2D1DeviceContext = interop.BeginDraw(None, &mut at)?;
            dc.SetDpi(96.0, 96.0);
            dc.SetTransform(&Matrix3x2::identity());
            let (x, y) = (at.x as f32, at.y as f32);
            let own = D2D_RECT_F {
                left: x,
                top: y,
                right: x + self.size.0 as f32,
                bottom: y + self.size.1 as f32,
            };
            dc.PushAxisAlignedClip(&own, D2D1_ANTIALIAS_MODE_ALIASED);
            dc.Clear(None);
            let p = Painter::new(&dc, stage.kit(), scale, (x, y));
            body(&p);
            p.end();
            dc.PopAxisAlignedClip();
            interop.EndDraw()
        }
    }
}
