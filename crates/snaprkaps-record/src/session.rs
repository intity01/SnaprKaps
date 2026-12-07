//! Background recording worker thread with atomic pause/stop/cancel, ink compositing & pacing.

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use snaprkaps_annotate::Image;

use crate::audio::AudioMixer;
use crate::gif::GifEncoder;
use crate::ink::InkBoard;
use crate::model::{next_output_path, RecordConfig, RecordFormat, RecordOutput, RecordStats};
use crate::mp4::Mp4Encoder;
use crate::mp4_types::ComGuard;
use crate::source::{CaptureSource, PollStatus};

enum ActiveEncoder {
    Mp4(Mp4Encoder),
    Gif(Box<GifEncoder>),
}

struct Controls {
    paused: AtomicBool,
    mic_muted: AtomicBool,
    stop: AtomicBool,
    cancel: AtomicBool,
    elapsed_ms: AtomicU64,
    frames: AtomicU64,
    mic_level_milli: AtomicU16,
    system_level_milli: AtomicU16,
}

pub struct Recorder {
    ctrl: Arc<Controls>,
    ink: Arc<Mutex<InkBoard>>,
    join: Option<JoinHandle<()>>,
}

impl Recorder {
    pub fn start(
        cfg: RecordConfig,
        ink: Arc<Mutex<InkBoard>>,
        t0: Instant,
        on_done: impl FnOnce(Result<RecordOutput, String>) + Send + 'static,
    ) -> Self {
        let ctrl = Arc::new(Controls {
            paused: AtomicBool::new(false),
            mic_muted: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            elapsed_ms: AtomicU64::new(0),
            frames: AtomicU64::new(0),
            mic_level_milli: AtomicU16::new(0),
            system_level_milli: AtomicU16::new(0),
        });
        let c = Arc::clone(&ctrl);
        let board = Arc::clone(&ink);
        let spawned = std::thread::Builder::new()
            .name("snaprkaps-record".into())
            .spawn(move || {
                let res = run_worker(cfg, &c, &board, t0);
                on_done(res);
            });
        let join = match spawned {
            Ok(j) => Some(j),
            Err(e) => {
                // Only called if OS refuses to spawn a thread; notify caller asynchronously isn't
                // possible here because `on_done` was moved into closure if Ok, wait:
                let _ = e;
                None
            }
        };
        Self { ctrl, ink, join }
    }

    pub fn set_paused(&self, paused: bool) {
        self.ctrl.paused.store(paused, Ordering::SeqCst);
    }

    pub fn set_mic_muted(&self, muted: bool) {
        self.ctrl.mic_muted.store(muted, Ordering::SeqCst);
        if muted {
            self.ctrl.mic_level_milli.store(0, Ordering::SeqCst);
        }
    }

    pub fn stop(&self) {
        self.ctrl.stop.store(true, Ordering::SeqCst);
    }

    pub fn cancel(&mut self) {
        self.ctrl.cancel.store(true, Ordering::SeqCst);
        self.ctrl.stop.store(true, Ordering::SeqCst);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }

    pub fn stats(&self) -> RecordStats {
        RecordStats {
            elapsed_ms: self.ctrl.elapsed_ms.load(Ordering::SeqCst),
            frames: self.ctrl.frames.load(Ordering::SeqCst),
            paused: self.ctrl.paused.load(Ordering::SeqCst),
            mic_muted: self.ctrl.mic_muted.load(Ordering::SeqCst),
            mic_level_milli: self.ctrl.mic_level_milli.load(Ordering::SeqCst),
            system_level_milli: self.ctrl.system_level_milli.load(Ordering::SeqCst),
        }
    }

    pub fn ink(&self) -> &Arc<Mutex<InkBoard>> {
        &self.ink
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.ctrl.stop.store(true, Ordering::SeqCst);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

fn run_worker(
    cfg: RecordConfig,
    ctrl: &Controls,
    ink: &Mutex<InkBoard>,
    ink_t0: Instant,
) -> Result<RecordOutput, String> {
    std::fs::create_dir_all(&cfg.output_dir)
        .map_err(|e| format!("Cannot create recordings folder: {e}"))?;
    let path = next_output_path(&cfg.output_dir, cfg.format);
    let mut source = CaptureSource::open(cfg.target)?;
    let (w, h) = (source.width, source.height);
    let fps = cfg.fps.max(1);

    let mut raw_bgra = vec![0u8; w as usize * h as usize * 4];
    let got_first = source.wait_first_frame(Duration::from_secs(2), &mut raw_bgra)?;
    if !got_first && cfg.format == RecordFormat::Mp4 {
        raw_bgra.fill(0);
    }
    let thumb = Image::from_bgra(w, h, raw_bgra.clone())
        .ok_or_else(|| "Invalid recording frame dimensions".to_string())?;

    let _com = ComGuard::init()?;
    let mut audio = if cfg.format == RecordFormat::Mp4 && cfg.audio.any() {
        AudioMixer::open(cfg.audio, &cfg.audio_devices)
    } else {
        None
    };

    let mut enc = match cfg.format {
        RecordFormat::Mp4 => ActiveEncoder::Mp4(Mp4Encoder::create_with_com(
            &path,
            w,
            h,
            fps,
            audio.is_some(),
            None,
        )?),
        RecordFormat::Gif => ActiveEncoder::Gif(Box::new(GifEncoder::create(&path, w, h, fps)?)),
    };

    let mut comp_bgra = Vec::new();
    let frame_dur_100ns = 10_000_000i64 / i64::from(fps);
    let frame_period = Duration::from_nanos(1_000_000_000 / u64::from(fps));
    let mut active_ns = 0u128;
    let mut frame_idx = 0u64;

    if !ctrl.cancel.load(Ordering::SeqCst) {
        let send_buf = composite_frame(&raw_bgra, &mut comp_bgra, w, h, ink, ink_t0);
        match &mut enc {
            ActiveEncoder::Mp4(m) => m.write_bgra(send_buf, 0, frame_dur_100ns)?,
            ActiveEncoder::Gif(g) => g.write_bgra(send_buf, w, h)?,
        }
        frame_idx = 1;
        ctrl.frames.store(1, Ordering::SeqCst);
    }

    let mut last_tick = Instant::now();
    loop {
        if ctrl.stop.load(Ordering::SeqCst) {
            break;
        }
        let now = Instant::now();
        let dt = now.saturating_duration_since(last_tick);
        last_tick = now;

        if ctrl.paused.load(Ordering::SeqCst) {
            if let Some(a) = &mut audio {
                a.discard();
            }
            ctrl.mic_level_milli.store(0, Ordering::SeqCst);
            ctrl.system_level_milli.store(0, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(40));
            last_tick = Instant::now();
            continue;
        }
        active_ns += dt.as_nanos();
        ctrl.elapsed_ms
            .store((active_ns / 1_000_000) as u64, Ordering::SeqCst);

        match source.poll_latest(&mut raw_bgra)? {
            PollStatus::NewFrame | PollStatus::Unchanged => {}
            PollStatus::TargetClosed => break,
        }

        let send_buf = composite_frame(&raw_bgra, &mut comp_bgra, w, h, ink, ink_t0);
        let pts_100ns = (frame_idx as i64) * frame_dur_100ns;
        match &mut enc {
            ActiveEncoder::Mp4(m) => {
                m.write_bgra(send_buf, pts_100ns, frame_dur_100ns)?;
                if let Some(a) = &mut audio {
                    let muted = ctrl.mic_muted.load(Ordering::SeqCst);
                    let (chunks, mic_level, sys_level) = a.drain_chunks(active_ns, muted);
                    if !chunks.is_empty() {
                        ctrl.system_level_milli.store(sys_level, Ordering::SeqCst);
                    }
                    if muted {
                        ctrl.mic_level_milli.store(0, Ordering::SeqCst);
                    } else if !chunks.is_empty() {
                        ctrl.mic_level_milli.store(mic_level, Ordering::SeqCst);
                    }
                    for (pcm, a_pts, a_dur) in chunks {
                        m.write_pcm_i16(&pcm, a_pts, a_dur)?;
                    }
                }
            }
            ActiveEncoder::Gif(g) => g.write_bgra(send_buf, w, h)?,
        }
        frame_idx += 1;
        ctrl.frames.store(frame_idx, Ordering::SeqCst);

        let target_ns = u128::from(frame_idx) * u128::from(frame_period.as_nanos() as u64);
        if target_ns > active_ns {
            let sleep_ns = (target_ns - active_ns).min(50_000_000) as u64;
            std::thread::sleep(Duration::from_nanos(sleep_ns));
        }
    }

    let cancelled = ctrl.cancel.load(Ordering::SeqCst);
    if cancelled || frame_idx == 0 {
        drop(enc);
        let _ = std::fs::remove_file(&path);
        return Err("Recording cancelled".into());
    }
    match enc {
        ActiveEncoder::Mp4(m) => m.finish()?,
        ActiveEncoder::Gif(g) => g.finish()?,
    }
    Ok(RecordOutput {
        path,
        thumbnail: thumb,
        duration_ms: ctrl.elapsed_ms.load(Ordering::SeqCst),
        frames: frame_idx,
        format: cfg.format,
    })
}

fn composite_frame<'a>(
    raw: &'a [u8],
    comp: &'a mut Vec<u8>,
    w: u32,
    h: u32,
    ink: &Mutex<InkBoard>,
    ink_t0: Instant,
) -> &'a [u8] {
    let ink_now = ink_t0.elapsed().as_millis() as u64;
    let has_ink = ink
        .lock()
        .map(|mut b| {
            b.prune_laser(ink_now);
            b.has_content()
        })
        .unwrap_or(false);
    if !has_ink {
        return raw;
    }
    comp.resize(raw.len(), 0);
    comp.copy_from_slice(raw);
    if let Ok(b) = ink.lock() {
        b.composite_onto_bgra(comp, w, h, ink_now);
    }
    comp
}
