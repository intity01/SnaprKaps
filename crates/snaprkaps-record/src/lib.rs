//! Streaming screen recording (MP4 H.264 + GIF89a) and live annotation compositing.

#![cfg(windows)]

pub mod audio;
pub mod audio_mix;
pub mod gif;
mod gif_lzw;
mod gif_quant;
pub mod ink;
pub mod model;
pub mod mp4;
mod mp4_types;
pub mod nv12;
pub mod scale;
pub mod session;
mod source;

pub use ink::{InkBoard, InkTool, INK_COLORS, LASER_TTL_MS};
pub use model::{
    even_dimensions, format_elapsed, h264_bitrate, next_output_path, AudioConfig, RecordConfig,
    RecordFormat, RecordOutput, RecordStats, RecordTarget,
};
pub use session::Recorder;
