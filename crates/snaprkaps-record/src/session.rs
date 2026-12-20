//! The recorder's handle: starts the recording thread and tells it to pause, stop or cancel.

use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Instant;

use crate::ink::InkBoard;
use crate::model::{RecordConfig, RecordOutput, RecordStats};
use crate::session_run::run_worker;
use crate::session_spawn::spawn_or_report;

pub(crate) struct Controls {
    pub paused: AtomicBool,
    pub mic_muted: AtomicBool,
    pub stop: AtomicBool,
    pub cancel: AtomicBool,
    pub elapsed_ms: AtomicU64,
    pub frames: AtomicU64,
    pub mic_level_milli: AtomicU16,
    pub system_level_milli: AtomicU16,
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
        let join = spawn_or_report(
            std::thread::Builder::new().name("snaprkaps-record".into()),
            move || run_worker(cfg, &c, &board, t0),
            on_done,
        );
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
