//! The selection overlay: one borderless, topmost Win32 window over the whole virtual screen,
//! drawn with Direct2D into a DirectComposition swap chain.
//!
//! The window is created once at startup and kept hidden, so showing it costs no window
//! creation. It is excluded from screen capture (`WDA_EXCLUDEFROMCAPTURE`), which lets snapr
//! show the dimmed overlay *before* the capture finishes without the dim ending up in the image.

#![cfg(windows)]

mod render;
mod window;

use snapr_capture::{Canvas, Gpu};
use snapr_core::{Desktop, Rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows_core::Result;

pub use window::OverlayEvent;

use render::Renderer;

/// Frame statistics for the current or last selection session.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub frames: u32,
    /// Longest drawing work for one frame in milliseconds (excludes the vsync wait).
    pub max_frame_ms: f64,
}

pub struct Overlay {
    hwnd: HWND,
    renderer: Option<Renderer>,
    desktop: Desktop,
    stats: FrameStats,
}

impl Overlay {
    /// Registers the window class and creates the hidden overlay window.
    pub fn new() -> Result<Self> {
        Ok(Self {
            hwnd: window::create()?,
            renderer: None,
            desktop: Desktop::default(),
            stats: FrameStats::default(),
        })
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn is_visible(&self) -> bool {
        window::is_visible(self.hwnd)
    }

    /// Builds the swap chain and Direct2D resources for `desktop` ahead of time, so the first
    /// hotkey press is as fast as every later one. Does nothing if they already fit.
    pub fn prepare(&mut self, gpu: &Gpu, desktop: &Desktop) -> Result<()> {
        let b = desktop.bounds();
        let fits = self
            .renderer
            .as_ref()
            .is_some_and(|r| r.fits(gpu, b.width(), b.height()));
        if !fits {
            self.renderer = None;
            self.renderer = Some(Renderer::new(
                gpu,
                self.hwnd,
                b.width() as u32,
                b.height() as u32,
            )?);
        }
        Ok(())
    }

    /// Covers `desktop` and shows the first (dim-only) frame **without taking focus**, so an
    /// open menu or tooltip stays open long enough to be captured. Returns once the compositor
    /// has put that frame on screen. Call [`Overlay::activate`] once the capture is done.
    pub fn show(&mut self, gpu: &Gpu, desktop: &Desktop) -> Result<()> {
        self.prepare(gpu, desktop)?;
        self.desktop = desktop.clone();
        self.stats = FrameStats::default();
        window::cover(self.hwnd, desktop.bounds());
        self.draw(None)?;
        window::show_inactive(self.hwnd);
        // SAFETY: plain call; waits for the next composition pass.
        unsafe { DwmFlush()? };
        Ok(())
    }

    /// Takes keyboard focus so Esc works.
    pub fn activate(&self) {
        window::activate(self.hwnd);
    }

    /// Switches the background from the live (dimmed) desktop to the frozen capture.
    pub fn set_canvas(&mut self, canvas: &Canvas) -> Result<()> {
        match self.renderer.as_mut() {
            Some(r) => r.set_canvas(canvas),
            None => Ok(()),
        }
    }

    /// Draws the frame for `selection` (virtual-desktop coordinates; `None` while not dragging).
    pub fn draw(&mut self, selection: Option<Rect>) -> Result<()> {
        let Some(r) = self.renderer.as_mut() else {
            return Ok(());
        };
        let ms = r.draw(&self.desktop, selection)?;
        self.stats.frames += 1;
        self.stats.max_frame_ms = self.stats.max_frame_ms.max(ms);
        Ok(())
    }

    /// Hides the overlay and drops the frozen image. The next show starts from a clear frame,
    /// so an old screenshot can never flash on screen.
    ///
    /// Hiding is instant; clearing waits for a vertical blank, so call [`Overlay::hide`] first,
    /// do the urgent work (the clipboard copy), then [`Overlay::reset`].
    pub fn hide(&mut self) {
        window::hide(self.hwnd);
    }

    /// Drops the frozen image and paints a clear frame, ready for the next show. Also discards
    /// input that arrived while hiding (for example the deactivation it causes), so it cannot
    /// cancel the next session.
    pub fn reset(&mut self) {
        if let Some(r) = self.renderer.as_mut() {
            r.clear_canvas();
        }
        window::take_events();
    }

    /// Releases the swap chain and Direct2D resources, to keep idle memory low.
    pub fn release_gpu(&mut self) {
        self.renderer = None;
    }

    pub fn stats(&self) -> FrameStats {
        self.stats
    }

    /// Input and display events collected by the window procedure since the last call.
    pub fn take_events(&self) -> Vec<OverlayEvent> {
        window::take_events()
    }
}
