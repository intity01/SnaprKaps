//! Glass over the living desktop: Windows blurs what is behind the window while it moves, and
//! the bar's own drawing lies on top. For the recording bar; the capture bar stands on a frozen
//! picture and needs none of this.

mod pane;
mod skin;

pub use pane::Pane;

use std::cell::RefCell;

use snaprkaps_capture::Gpu;
use windows::core::{h, Interface, Result};
use windows::System::{DispatcherQueue, DispatcherQueueController};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_HOSTBACKDROPBRUSH};
use windows::Win32::System::WinRT::Composition::{ICompositorDesktopInterop, ICompositorInterop};
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
};
use windows::UI::Composition::{
    CompositionBrush, CompositionEffectSourceParameter, CompositionGraphicsDevice, Compositor,
};
use windows_core::BOOL;

use crate::glass::{Area, Kit, Shadow};

thread_local! {
    /// Composition needs a dispatcher queue on its thread; made once and kept, as ending one
    /// takes a message loop.
    static QUEUE: RefCell<Option<DispatcherQueueController>> = const { RefCell::new(None) };
}

fn need_queue() -> Result<()> {
    if DispatcherQueue::GetForCurrentThread().is_ok() {
        return Ok(());
    }
    let options = DispatcherQueueOptions {
        dwSize: size_of::<DispatcherQueueOptions>() as u32,
        threadType: DQTYPE_THREAD_CURRENT,
        apartmentType: DQTAT_COM_STA,
    };
    // SAFETY: a complete options struct; the controller lives as long as its thread.
    let queue = unsafe { CreateDispatcherQueueController(options) }?;
    QUEUE.with(|q| *q.borrow_mut() = Some(queue));
    Ok(())
}

/// What the live glass windows of one bar share: the compositor, the drawing device, the kit.
pub struct Stage {
    pub(crate) compositor: Compositor,
    pub(crate) device: CompositionGraphicsDevice,
    dc: ID2D1DeviceContext,
    kit: Kit,
}

impl Stage {
    pub fn new(gpu: &Gpu) -> Result<Self> {
        need_queue()?;
        let compositor = Compositor::new()?;
        // SAFETY: object creation on the live device; every object is kept by reference count.
        let (device, dc) = unsafe {
            let d2d: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let d2d = d2d.CreateDevice(&gpu.dxgi)?;
            let dc = d2d.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetDpi(96.0, 96.0);
            let interop = compositor.cast::<ICompositorInterop>()?;
            (interop.CreateGraphicsDevice(&d2d)?, dc)
        };
        let kit = Kit::new(&dc)?;
        Ok(Self {
            compositor,
            device,
            dc,
            kit,
        })
    }

    pub fn kit(&self) -> &Kit {
        &self.kit
    }

    /// Makes `shadow` anew if `plates` changed. Draw it later with [`Shadow::made`].
    pub fn cast(&self, shadow: &mut Shadow, plates: &[(Area, f32)], scale: f32) -> Result<()> {
        shadow.get(&self.dc, plates, scale).map(|_| ())
    }

    /// A picture (B G R A, top row first) for this stage's windows.
    pub fn picture(&self, width: u32, height: u32, bgra: &[u8]) -> Option<ID2D1Bitmap1> {
        crate::glass::picture(&self.dc, width, height, bgra)
    }

    /// The countdown's number; see [`crate::glass::digit`].
    pub fn digit(&self, text: &str, side: f32, scale: f32) -> Result<ID2D1Bitmap1> {
        crate::glass::digit(&self.dc, &self.kit, text, side, scale)
    }

    /// What is behind `hwnd`, blurred by Windows and toned like the mock-up. An error means this
    /// Windows cannot do it: draw the solid look.
    fn behind(&self, hwnd: HWND) -> Result<CompositionBrush> {
        let on = BOOL(1);
        // SAFETY: a live BOOL with its size given. Fails on Windows 10.
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_HOSTBACKDROPBRUSH,
                (&on as *const BOOL).cast(),
                size_of::<BOOL>() as u32,
            )?;
        }
        let name = h!("behind");
        let source = CompositionEffectSourceParameter::Create(name)?;
        let effect = skin::toned(source.cast()?);
        let brush = self
            .compositor
            .CreateEffectFactory(&effect)?
            .CreateBrush()?;
        brush.SetSourceParameter(name, &self.compositor.CreateHostBackdropBrush()?)?;
        brush.cast()
    }

    fn target(&self, hwnd: HWND) -> Result<windows::UI::Composition::Desktop::DesktopWindowTarget> {
        let interop = self.compositor.cast::<ICompositorDesktopInterop>()?;
        // SAFETY: the caller's own live window; one target per window.
        unsafe { interop.CreateDesktopWindowTarget(hwnd, true) }
    }
}
