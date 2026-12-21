//! Streaming screen recording (MP4 H.264 + GIF89a) and live annotation compositing.

#![cfg(windows)]

pub mod audio;
pub mod audio_devices;
pub mod audio_mix;
pub mod disk;
pub mod frame_clock;
mod frame_store;
pub mod gif;
mod gif_lzw;
mod gif_quant;
mod gif_scale;
pub mod ink;
pub mod model;
pub mod mp4;
mod mp4_d3d;
mod mp4_hw;
mod mp4_open;
mod mp4_rate;
mod mp4_types;
pub mod nv12;
mod nv12_gpu;
mod pointer;
mod priority;
mod record_size;
pub mod scale;
pub mod session;
mod session_out;
mod session_run;
mod session_spawn;
mod source;

pub use audio_devices::{list_audio_devices, next_device_id, short_device_name, AudioDevice};
pub use disk::{
    free_disk_bytes, must_stop_recording, too_little_to_start, MIN_FREE_TO_START,
    MIN_FREE_WHILE_RECORDING,
};
pub use ink::{InkBoard, InkTool, INK_COLORS, LASER_TTL_MS};
pub use model::{
    even_dimensions, format_elapsed, h264_bitrate, next_output_path, AudioConfig,
    AudioDeviceSelection, LostSound, RecordConfig, RecordFormat, RecordOutput, RecordSize,
    RecordStats, RecordTarget,
};
pub use mp4_hw::hardware_h264_available;
pub use session::Recorder;
