//! The selection overlay: one borderless, topmost Win32 window over the whole virtual screen,
//! drawn with Direct2D into a DirectComposition swap chain.
//!
//! The window is created once at startup and kept hidden, so showing it costs no window
//! creation. It is excluded from screen capture (`WDA_EXCLUDEFROMCAPTURE`), which lets SnaprKaps
//! show the dimmed overlay *before* the capture finishes without the dim ending up in the image.

#![cfg(windows)]

mod bar_anim;
mod bar_cache;
mod bar_draw;
mod bar_icons;
mod bar_layer;
mod bar_res;
mod render;
mod window;

use snaprkaps_capture::icons::AppIcon;
use snaprkaps_capture::{Canvas, Gpu};
use snaprkaps_core::bar::BarLayout;
use snaprkaps_core::{Desktop, Rect};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows_core::Result;

pub use bar_layer::BarView;
pub use window::OverlayEvent;

use render::Renderer;

/// Frame statistics for the current or last selection session.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub frames: u32,
    /// Longest drawing work for one frame in milliseconds (excludes the vsync wait).
    pub max_frame_ms: f64,
    pub bar_in_first_frame: bool,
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

    /// Covers `desktop` and shows the first (dim + Mode Bar) frame **without taking focus**, so an
    /// open menu or tooltip stays open long enough to be captured. Returns once the compositor
    /// has put that frame on screen. Call [`Overlay::activate`] once the capture is done.
    pub fn show(
        &mut self,
        gpu: &Gpu,
        desktop: &Desktop,
        bar: Option<(&BarLayout, u32)>,
    ) -> Result<()> {
        self.prepare(gpu, desktop)?;
        self.desktop = desktop.clone();
        self.stats = FrameStats::default();
        window::set_bar_cursor(false);
        window::cover(self.hwnd, desktop.bounds());
        let view = bar.map(|(layout, dpi)| BarView {
            layout,
            dpi,
            hover: None,
            dim_idle: false,
            animate: false,
        });
        self.draw(None, view)?;
        // Read from the renderer after the frame was presented, not from what was asked for.
        self.stats.bar_in_first_frame = self.renderer.as_ref().is_some_and(|r| r.drew_bar());
        window::show_inactive(self.hwnd);
        // SAFETY: plain call; waits for the next composition pass.
        unsafe { DwmFlush()? };
        Ok(())
    }

    pub fn set_icons(&mut self, icons: &[AppIcon]) {
        if let Some(r) = self.renderer.as_mut() {
            r.set_icons(icons);
        }
    }

    pub fn warm_bar(&mut self, layout: &BarLayout, dpi: u32) -> Result<()> {
        match self.renderer.as_mut() {
            Some(r) => r.warm_bar(layout, dpi),
            None => Ok(()),
        }
    }

    pub fn has_icon(&self, exe_name: &str) -> bool {
        self.renderer.as_ref().is_some_and(|r| r.has_icon(exe_name))
    }

    pub fn set_over_bar(&self, over: bool) {
        window::set_bar_cursor(over);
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

    /// Draws the frame for `selection` and optional Mode Bar (hidden while dragging).
    /// While a fade is running, [`OverlayEvent::Tick`] asks for the next frame.
    pub fn draw(&mut self, selection: Option<Rect>, bar: Option<BarView<'_>>) -> Result<()> {
        let Some(r) = self.renderer.as_mut() else {
            return Ok(());
        };
        let ms = r.draw(&self.desktop, selection, bar.as_ref())?;
        window::set_ticking(self.hwnd, r.animating(bar.as_ref()));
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

#[cfg(test)]
mod bar_preview_tests;
