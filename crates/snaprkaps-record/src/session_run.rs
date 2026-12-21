//! The recording thread's work: captures, adds the ink and the sound, and writes the file in step
//! with the frame grid.

use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use snaprkaps_annotate::Image;

use crate::audio::AudioMixer;
use crate::frame_clock::{ActiveTime, FrameClock};
use crate::ink::InkBoard;
use crate::model::{next_output_path, RecordConfig, RecordFormat, RecordOutput};
use crate::mp4::Mp4Encoder;
use crate::mp4_types::ComGuard;
use crate::priority::CapturePriority;
use crate::session::Controls;
use crate::session_out::Output;
use crate::source::{qpc_now_100ns, CaptureSource, PollStatus};

/// How long after a slot starts the frame for it is picked: half a refresh on a 60 Hz screen, so
/// the frame drawn nearest the slot time has arrived even when it was drawn just after it.
const LOOKAHEAD_NS: u128 = 8_000_000;

pub(crate) fn run_worker(
    cfg: RecordConfig,
    ctrl: &Controls,
    ink: &Mutex<InkBoard>,
    ink_t0: Instant,
) -> Result<RecordOutput, String> {
    std::fs::create_dir_all(&cfg.output_dir)
        .map_err(|e| format!("Cannot create recordings folder: {e}"))?;
    let path = next_output_path(&cfg.output_dir, cfg.format);
    // GIF work is heavy enough to slow the PC when put first, and has time to spare.
    let _priority = (cfg.format == RecordFormat::Mp4).then(CapturePriority::enter);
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
    let (audio, lost_sound) = if cfg.format == RecordFormat::Mp4 {
        AudioMixer::open(cfg.audio, &cfg.audio_devices)
    } else {
        (None, None)
    };

    let mut out = match Output::open(&cfg, &path, w, h, audio.is_some()) {
        Ok(out) => out,
        Err(e) => {
            // The file is made before the encoder says no.
            let _ = std::fs::remove_file(&path);
            return Err(e);
        }
    };
    if out.takes_nv12() {
        source.convert_on_card();
    }
    let mut clock = FrameClock::new(fps);
    let ink = (ink, ink_t0);
    let ended = record(
        &mut source,
        raw_bgra,
        ink,
        audio,
        &mut out,
        &mut clock,
        ctrl,
    );

    let cancelled = ctrl.cancel.load(Ordering::SeqCst);
    let frames = ctrl.frames.load(Ordering::SeqCst);
    if cancelled || frames == 0 {
        drop(out);
        let _ = std::fs::remove_file(&path);
        let why = ended.err().filter(|_| !cancelled);
        return Err(why.unwrap_or_else(|| "Recording cancelled".into()));
    }
    let (size, hardware_encoder) = (out.size(), out.hardware_encoder());
    if let Err(e) = out.finish(clock.slots()) {
        if cfg.format == RecordFormat::Mp4 {
            // Without its index no player opens it. A GIF plays up to where it ends.
            let _ = std::fs::remove_file(&path);
        }
        return Err(ended.err().unwrap_or(e));
    }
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
        lost_sound,
        cut_short: ended.err(),
    })
}

/// Records until it is told to stop. After an error the frames written so far still make a clip.
fn record(
    source: &mut CaptureSource,
    mut raw_bgra: Vec<u8>,
    (ink, ink_t0): (&Mutex<InkBoard>, Instant),
    mut audio: Option<AudioMixer>,
    out: &mut Output,
    clock: &mut FrameClock,
    ctrl: &Controls,
) -> Result<(), String> {
    let (w, h) = (source.width, source.height);
    let mut comp_bgra = Vec::new();
    // The picture differs from the one written last.
    let (mut changed, mut had_ink) = (true, false);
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
            PollStatus::NewFrame => changed = true,
            PollStatus::Unchanged => {}
            PollStatus::TargetClosed => break,
        }
        let inked = has_ink(ink, ink_t0);
        // Ink moves and fades by itself; when it is gone the picture below has to come back.
        changed |= inked || had_ink;
        had_ink = inked;
        if !std::mem::take(&mut changed) {
            out.write_video(None, slot)?;
        } else if inked || !out.write_nv12(|nv12| source.nv12(nv12), slot)? {
            source.fetch(&mut raw_bgra)?;
            let picture = if inked {
                add_ink(&raw_bgra, &mut comp_bgra, (w, h), ink, ink_t0);
                &comp_bgra
            } else {
                &raw_bgra
            };
            out.write_video(Some(picture), slot)?;
        }
        if let (Some(a), Some(m)) = (&mut audio, out.mp4()) {
            write_audio(a, m, ctrl, active_ns)?;
        }
        frames += 1;
        ctrl.frames.store(frames, Ordering::SeqCst);
    }
    Ok(())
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

/// There is ink to draw; laser trails that have faded out are forgotten.
fn has_ink(ink: &Mutex<InkBoard>, ink_t0: Instant) -> bool {
    let now = ink_t0.elapsed().as_millis() as u64;
    ink.lock().is_ok_and(|mut b| {
        b.prune_laser(now);
        b.has_content()
    })
}

/// Puts the ink over `raw` into `comp`.
fn add_ink(
    raw: &[u8],
    comp: &mut Vec<u8>,
    (w, h): (u32, u32),
    ink: &Mutex<InkBoard>,
    ink_t0: Instant,
) {
    comp.resize(raw.len(), 0);
    comp.copy_from_slice(raw);
    if let Ok(b) = ink.lock() {
        b.composite_onto_bgra(comp, w, h, ink_t0.elapsed().as_millis() as u64);
    }
}
