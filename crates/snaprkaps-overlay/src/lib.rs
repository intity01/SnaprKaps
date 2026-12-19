//! The selection overlay: one borderless, topmost Win32 window over the whole virtual screen,
//! drawn with Direct2D into a DirectComposition swap chain.
//!
//! The window is created once at startup and kept hidden, so showing it costs no window
//! creation. It is excluded from screen capture (`WDA_EXCLUDEFROMCAPTURE`), which lets SnaprKaps
//! show the dimmed overlay *before* the capture finishes without the dim ending up in the image.

#![cfg(windows)]

mod bar_anim;
mod bar_layer;
mod bar_look;
mod bar_press;
pub mod glass;
mod labels;
pub mod live;
mod render;
mod render_init;
mod sel_anim;
mod ticker;
mod viewfinder;
mod window;

use snaprkaps_capture::icons::AppIcon;
use snaprkaps_capture::{Canvas, Gpu};
use snaprkaps_core::bar::BarLayout;
use snaprkaps_core::Desktop;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows_core::Result;

pub use bar_anim::{tip_alpha, TIP_DELAY};
pub use bar_layer::BarView;
pub use bar_press::Press;
pub use viewfinder::SelectionView;
pub use window::OverlayEvent;

use render::Renderer;

/// Frame statistics for the current or last selection session.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub frames: u32,
    /// Longest drawing work for one frame in milliseconds (excludes the vsync wait).
    pub max_frame_ms: f64,
    pub bar_in_first_frame: bool,
    /// Frames drawn because the mouse moved, and the time from that move arriving to the
    /// frame handed to the screen (`Present` returned), in milliseconds.
    pub input_frames: u32,
    pub input_lag_sum_ms: f64,
    pub input_lag_max_ms: f64,
    /// Frames waiting to reach the screen after each Present: worst and total (for average).
    pub queued_max: u32,
    pub queued_sum: u64,
    pub queued_samples: u32,
}

pub struct Overlay {
    hwnd: HWND,
    renderer: Option<Renderer>,
    desktop: Desktop,
    stats: FrameStats,
    /// Since when draw requests have been put off to a refresh tick.
    solid: bool,
    deferred: Option<std::time::Instant>,
}

impl Overlay {
    /// Registers the window class and creates the hidden overlay window.
    pub fn new() -> Result<Self> {
        Ok(Self {
            hwnd: window::create()?,
            renderer: None,
            desktop: Desktop::default(),
            stats: FrameStats::default(),
            solid: false,
            deferred: None,
        })
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn is_visible(&self) -> bool {
        window::is_visible(self.hwnd)
    }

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
        bar: Option<&BarLayout>,
        animate: bool,
    ) -> Result<()> {
        self.prepare(gpu, desktop)?;
        self.desktop = desktop.clone();
        self.stats = FrameStats::default();
        self.deferred = None;
        if let Some(r) = self.renderer.as_mut() {
            r.set_solid(self.solid);
            r.begin_open();
        }
        window::set_bar_cursor(false);
        window::cover(self.hwnd, desktop.bounds());
        let view = bar.map(|layout| BarView {
            layout,
            hover: None,
            dim_idle: false,
            animate: false,
            pressed: false,
        });
        self.draw_styled(None, view, animate)?;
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

    pub fn warm_bar(&mut self, layout: &BarLayout) -> Result<()> {
        match self.renderer.as_mut() {
            Some(r) => r.warm_bar(layout),
            None => Ok(()),
        }
    }

    /// `true` draws the bar with its solid fill from the next [`Overlay::show`] on: Windows
    /// transparency effects are off.
    pub fn set_solid(&mut self, solid: bool) {
        self.solid = solid;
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

    /// Draws the frame with explicit viewfinder style/label and overlay animation control.
    pub fn draw_styled(
        &mut self,
        selection: Option<SelectionView<'_>>,
        bar: Option<BarView<'_>>,
        animate: bool,
    ) -> Result<()> {
        let Some(r) = self.renderer.as_mut() else {
            return Ok(());
        };
        // A frame is still waiting for the screen: drawing another now would only queue behind
        // it and show the pointer late. Draw the newest state on the next refresh tick instead
        // (for at most 20 ms, in case Windows keeps reporting a frame in flight).
        let queued = r.queued();
        let since = *self.deferred.get_or_insert_with(std::time::Instant::now);
        if queued.is_some_and(|q| q >= 2) && since.elapsed() < std::time::Duration::from_millis(20)
        {
            window::set_ticking(self.hwnd, true);
            return Ok(());
        }
        self.deferred = None;
        let ms = r.draw(&self.desktop, selection, bar.as_ref(), animate)?;
        window::set_ticking(self.hwnd, r.animating(animate));
        self.stats.frames += 1;
        self.stats.max_frame_ms = self.stats.max_frame_ms.max(ms);
        if let Some(q) = queued {
            self.stats.queued_max = self.stats.queued_max.max(q);
            self.stats.queued_sum += u64::from(q);
            self.stats.queued_samples += 1;
        }
        if let Some(at) = window::take_input_at() {
            let lag = at.elapsed().as_secs_f64() * 1000.0;
            self.stats.input_frames += 1;
            self.stats.input_lag_sum_ms += lag;
            self.stats.input_lag_max_ms = self.stats.input_lag_max_ms.max(lag);
        }
        Ok(())
    }

    /// Starts the quick `100ms` Esc/cancel fade-out on the active overlay; keeps ticking until done.
    pub fn begin_fade_out(&mut self) -> bool {
        let Some(r) = self.renderer.as_mut() else {
            return false;
        };
        if r.begin_fade_out().is_ok() {
            window::set_ticking(self.hwnd, true);
            true
        } else {
            false
        }
    }

    /// Steps an active cancel fade-out; returns `true` when finished so caller can hide & reset.
    pub fn step_fade_out(&mut self) -> bool {
        let Some(r) = self.renderer.as_mut() else {
            return true;
        };
        r.step_fade_out().unwrap_or(true)
    }

    pub fn hide(&mut self) {
        window::hide(self.hwnd);
    }

    pub fn reset(&mut self) {
        if let Some(r) = self.renderer.as_mut() {
            r.clear_canvas();
        }
        window::take_events();
    }

    pub fn release_gpu(&mut self) {
        self.renderer = None;
    }

    pub fn stats(&self) -> FrameStats {
        self.stats
    }

    pub fn take_events(&self) -> Vec<OverlayEvent> {
        window::take_events()
    }
}

#[cfg(test)]
mod bar_preview_tests;
#[cfg(test)]
mod bar_toggle_tests;
