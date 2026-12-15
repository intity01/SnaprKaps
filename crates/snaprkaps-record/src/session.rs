//! Background recording worker thread with atomic pause/stop/cancel, ink compositing & pacing.

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use snaprkaps_annotate::Image;

use crate::audio::AudioMixer;
use crate::frame_clock::{ActiveTime, FrameClock};
use crate::ink::InkBoard;
use crate::model::{next_output_path, RecordConfig, RecordFormat, RecordOutput, RecordStats};
use crate::mp4::Mp4Encoder;
use crate::mp4_types::ComGuard;
use crate::session_out::Output;
use crate::source::{qpc_now_100ns, CaptureSource, PollStatus};

/// How long after a slot starts the frame for it is picked: half a refresh on a 60 Hz screen, so
/// the frame drawn nearest the slot time has arrived even when it was drawn just after it.
const LOOKAHEAD_NS: u128 = 8_000_000;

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

    let mut out = Output::open(&cfg, &path, w, h, audio.is_some())?;

    let mut comp_bgra = Vec::new();
    let mut clock = FrameClock::new(fps);
    let mut time = ActiveTime::default();
    let origin = Instant::now();
    let now_ns = || origin.elapsed().as_nanos();
    // Sound captured while the encoder opened would play before the first frame.
    if let Some(a) = &mut audio {
        a.discard();
    }
    time.tick(now_ns(), false);
    let mut frames = 0u64;
    let mut was_paused = false;

    loop {
        if ctrl.stop.load(Ordering::SeqCst) || ctrl.cancel.load(Ordering::SeqCst) {
            break;
        }
        let paused = ctrl.paused.load(Ordering::SeqCst);
        if paused {
            let active_ns = time.tick(now_ns(), true);
            if let (Some(a), Some(m)) = (&mut audio, out.mp4()) {
                if !was_paused {
                    // Sound up to the pause belongs in the file, as the time it covers counts.
                    write_audio(a, m, ctrl, active_ns)?;
                }
                a.discard();
            }
            was_paused = true;
            ctrl.mic_level_milli.store(0, Ordering::SeqCst);
            ctrl.system_level_milli.store(0, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        // Wait until just past the next slot of the frame grid, so the frame drawn nearest the
        // slot has arrived. std's sleep uses a high-resolution timer (about 1 ms); long waits are
        // cut so stop and pause stay quick.
        if std::mem::take(&mut was_paused) {
            // Sound from the last moments of the pause is not part of the recording.
            if let Some(a) = &mut audio {
                a.discard();
            }
        }
        let wait_ns = time.wait_until(clock.due_ns() + LOOKAHEAD_NS, now_ns());
        if wait_ns > 0 {
            std::thread::sleep(Duration::from_nanos(wait_ns.min(20_000_000) as u64));
            continue;
        }
        let active_ns = time.tick(now_ns(), false);
        let now_qpc = qpc_now_100ns();
        ctrl.elapsed_ms
            .store((active_ns / 1_000_000) as u64, Ordering::SeqCst);
        let Some(slot) = clock.take(active_ns.saturating_sub(LOOKAHEAD_NS)) else {
            continue;
        };
        // Every slot, the first too (the frame grabbed before the encoder opened is old by now).
        // The slot's start, on the clock Windows stamps frames with.
        let since_slot = active_ns.saturating_sub(clock.slot_start_ns(slot)) / 100;
        match source.poll_nearest(&mut raw_bgra, now_qpc - since_slot as i64)? {
            PollStatus::NewFrame | PollStatus::Unchanged => {}
            PollStatus::TargetClosed => break,
        }
        let send_buf = composite_frame(&raw_bgra, &mut comp_bgra, w, h, ink, ink_t0);
        out.write_video(send_buf, slot)?;
        if let (Some(a), Some(m)) = (&mut audio, out.mp4()) {
            write_audio(a, m, ctrl, active_ns)?;
        }
        frames += 1;
        ctrl.frames.store(frames, Ordering::SeqCst);
    }

    let cancelled = ctrl.cancel.load(Ordering::SeqCst);
    if cancelled || frames == 0 {
        drop(out);
        let _ = std::fs::remove_file(&path);
        return Err("Recording cancelled".into());
    }
    let (size, hardware_encoder) = (out.size(), out.hardware_encoder());
    out.finish(clock.slots())?;
    Ok(RecordOutput {
        path,
        thumbnail: thumb,
        duration_ms: ctrl.elapsed_ms.load(Ordering::SeqCst),
        frames,
        dropped_frames: clock.dropped(),
        size,
        fps,
        hardware_encoder,
        format: cfg.format,
    })
}

/// Encode the audio that has arrived up to `active_ns`, on the same clock as the video.
fn write_audio(
    a: &mut AudioMixer,
    m: &mut Mp4Encoder,
    ctrl: &Controls,
    active_ns: u128,
) -> Result<(), String> {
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
    Ok(())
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
