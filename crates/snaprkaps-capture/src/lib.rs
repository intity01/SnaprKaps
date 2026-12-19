//! Screen capture for SnaprKaps.
//!
//! * [`Gpu`] owns one Direct3D 11 device shared by capture, overlay and readback, so a captured
//!   frame never leaves video memory until the user picks a region.
//! * [`monitors::current`] lists monitors in physical pixels with their effective DPI.
//! * [`CaptureJob`] grabs every monitor at once with Windows.Graphics.Capture and composes the
//!   frames into one canvas texture the size of the virtual screen.
//! * [`readback::read_region`] copies only the selected pixels back to the CPU.

#![cfg(windows)]

pub mod app_names;
pub mod apps;
mod gpu;
pub mod icons;
mod job;
pub mod monitors;
pub mod readback;
pub mod toplevel;
pub mod window_capture;

pub use gpu::Gpu;
pub use job::{Canvas, CaptureJob};
pub use windows_core::{Error, Result};
