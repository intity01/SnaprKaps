//! Editor thread message pump: drives both annotation `View`s and the single `PrefsView`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use snaprkaps_annotate::{Fonts, Image};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, SetProcessWorkingSetSize, INFINITE,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::prefs_bridge::{PrefsHost, PrefsPage};
use crate::prefs_win::PrefsView;
use crate::view::{Status, View};
use crate::{gfx, place, Config, Report};

pub(crate) enum Cmd {
    OpenEditor(Image, Instant),
    OpenPrefs {
        page: PrefsPage,
        host: Box<PrefsHost>,
        opened: Instant,
    },
    UpdateConfig(Box<Config>),
}

pub(crate) fn run(
    rx: Receiver<Cmd>,
    id_tx: Sender<u32>,
    open: Arc<AtomicUsize>,
    mut config: Config,
) {
    let mut msg = MSG::default();
    // SAFETY: creates this thread's message queue before its id is published.
    unsafe {
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let _ = id_tx.send(GetCurrentThreadId());
    }
    let gpu = match gfx::Gpu::new() {
        Ok(g) => g,
        Err(e) => {
            if let Some(p) = &config.problem {
                let what = place::pick(
                    "เปิด editor ไม่ได้ (Direct3D)",
                    "The editor could not start Direct3D",
                );
                p(format!("{what}: {}", e.message()));
            }
            while let Ok(cmd) = rx.try_recv() {
                if matches!(cmd, Cmd::OpenEditor(..)) {
                    open.fetch_sub(1, Ordering::SeqCst);
                }
            }
            return;
        }
    };
    let fonts = Fonts::system().map(std::rc::Rc::new);
    let mut views: Vec<View> = Vec::new();
    let mut prefs: Option<PrefsView> = None;
    let mut cold = true;

    loop {
        // SAFETY: standard message pump on this thread.
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                return;
            }
            if msg.message == crate::WM_OPEN {
                drain_cmds(
                    &rx,
                    &gpu,
                    &fonts,
                    &open,
                    &mut config,
                    &mut views,
                    &mut prefs,
                    &mut cold,
                );
                continue;
            }
            // SAFETY: dispatching a message retrieved above.
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        let now = Instant::now();
        let mut wake: Option<Instant> = None;
        let before_views = views.len();
        let had_prefs = prefs.is_some();

        views.retain_mut(|v| match v.next_paint() {
            Some(t) if t <= now => {
                let keep = matches!(v.paint(&gpu), Status::Open);
                if !keep {
                    open.fetch_sub(1, Ordering::SeqCst);
                }
                keep
            }
            other => {
                wake = merge_wake(wake, other);
                true
            }
        });

        if let Some(p) = prefs.as_mut() {
            match p.next_paint() {
                Some(t) if t <= now => {
                    if matches!(p.paint(&gpu), Status::Closed) {
                        if let (Some(m), Some(show)) = (p.close_problem.take(), &config.problem) {
                            show(m);
                        }
                        prefs = None;
                    }
                }
                other => wake = merge_wake(wake, other),
            }
        }

        if views.is_empty() && prefs.is_none() && (before_views > 0 || had_prefs) {
            all_closed(&gpu, &config);
        }

        let timeout = wake.map_or(INFINITE, |t| {
            t.saturating_duration_since(Instant::now())
                .min(Duration::from_secs(60))
                .as_millis() as u32
        });
        let prefs_ready = prefs
            .as_ref()
            .is_some_and(|p| p.next_paint().is_some_and(|t| t <= Instant::now()));
        let views_ready = views
            .iter()
            .any(|v| v.next_paint().is_some_and(|t| t <= Instant::now()));
        if !prefs_ready && !views_ready {
            // SAFETY: waits for input or the next scheduled repaint.
            unsafe { MsgWaitForMultipleObjects(None, false, timeout, QS_ALLINPUT) };
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn drain_cmds(
    rx: &Receiver<Cmd>,
    gpu: &gfx::Gpu,
    fonts: &Option<std::rc::Rc<Fonts>>,
    open: &Arc<AtomicUsize>,
    config: &mut Config,
    views: &mut Vec<View>,
    prefs: &mut Option<PrefsView>,
    cold: &mut bool,
) {
    while let Ok(cmd) = rx.try_recv() {
        match cmd {
            Cmd::OpenEditor(img, clicked) => {
                let panel = config.frame.enabled;
                let outer = place::placement(&img, config.palette.len(), panel);
                let opened = (clicked, std::mem::replace(cold, false));
                match View::open(gpu, img, fonts.clone(), config, outer, opened) {
                    Ok(v) => views.push(v),
                    Err(e) => {
                        open.fetch_sub(1, Ordering::SeqCst);
                        if let Some(p) = &config.problem {
                            let what = place::pick(
                                "เปิดหน้าต่าง editor ไม่ได้",
                                "The editor window could not open",
                            );
                            p(format!("{what}: {}", e.message()));
                        }
                    }
                }
            }
            Cmd::OpenPrefs { page, host, opened } => {
                if let Some(existing) = prefs.as_mut() {
                    existing.focus();
                } else {
                    let is_cold = std::mem::replace(cold, false);
                    match PrefsView::open(
                        gpu,
                        page,
                        *host,
                        (opened, is_cold),
                        config.report.clone(),
                    ) {
                        Ok(pv) => *prefs = Some(pv),
                        Err(e) => {
                            if let Some(p) = &config.problem {
                                let what = place::pick(
                                    "เปิดหน้าตั้งค่าไม่ได้",
                                    "The settings window could not open",
                                );
                                p(format!("{what}: {}", e.message()));
                            }
                        }
                    }
                }
            }
            Cmd::UpdateConfig(new_cfg) => {
                *config = *new_cfg;
                for v in views.iter_mut() {
                    v.set_keys(&config.keys);
                }
            }
        }
    }
}

fn merge_wake(a: Option<Instant>, b: Option<Instant>) -> Option<Instant> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

/// The last window closed: hand egui's and the canvases' pages back to Windows.
fn all_closed(gpu: &gfx::Gpu, config: &Config) {
    // SAFETY: immediate context is used only on this thread; ClearState + Flush release D3D11
    // references now rather than lazily on the next frame.
    unsafe {
        gpu.context.ClearState();
        gpu.context.Flush();
    }
    // SAFETY: (usize::MAX, usize::MAX) asks Windows to trim this process's working set.
    let _ = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
    if let Some(r) = &config.report {
        r(Report::AllClosed);
    }
}
