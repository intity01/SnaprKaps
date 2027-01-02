//! Editor thread message pump: drives both annotation `View`s and the single `PrefsView`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use snaprkaps_annotate::{Cut, Fonts, Image};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, SetProcessWorkingSetSize, INFINITE,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::library_bridge::LibraryHost;
use crate::library_win::LibraryView;
use crate::prefs_bridge::{PrefsHost, PrefsPage};
use crate::prefs_win::PrefsView;
use crate::view::{Status, View};
use crate::{gfx, place, Config, Report};

pub(crate) enum Cmd {
    OpenEditor((Image, Cut), Instant),
    OpenPrefs {
        page: PrefsPage,
        host: Box<PrefsHost>,
        opened: Instant,
    },
    OpenLibrary(Box<LibraryHost>),
    UpdateConfig(Box<Config>),
}

struct LoopState {
    views: Vec<View>,
    prefs: Option<PrefsView>,
    library: Option<LibraryView>,
    cold: bool,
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
    let mut state = LoopState {
        views: Vec::new(),
        prefs: None,
        library: None,
        cold: true,
    };

    loop {
        // SAFETY: standard message pump on this thread.
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == WM_QUIT {
                return;
            }
            if msg.message == crate::WM_OPEN {
                drain_cmds(&rx, &gpu, &fonts, &open, &mut config, &mut state);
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
        let had_any = !state.views.is_empty() || state.prefs.is_some() || state.library.is_some();

        state.views.retain_mut(|v| match v.next_paint() {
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

        if let Some(p) = state.prefs.as_mut() {
            match p.next_paint() {
                Some(t) if t <= now => {
                    if matches!(p.paint(&gpu), Status::Closed) {
                        if let (Some(m), Some(show)) = (p.close_problem.take(), &config.problem) {
                            show(m);
                        }
                        state.prefs = None;
                    }
                }
                other => wake = merge_wake(wake, other),
            }
        }

        if let Some(lib) = state.library.as_mut() {
            match lib.next_paint() {
                Some(t) if t <= now => {
                    let (st, open_img) = lib.paint(&gpu);
                    if let Some(img) = open_img {
                        open_editor_view(
                            &gpu,
                            &fonts,
                            &open,
                            &config,
                            &mut state,
                            (img, Cut::Rect),
                            now,
                        );
                    }
                    if matches!(st, Status::Closed) {
                        state.library = None;
                    }
                }
                other => wake = merge_wake(wake, other),
            }
        }

        if state.views.is_empty() && state.prefs.is_none() && state.library.is_none() && had_any {
            all_closed(&gpu, &config);
        }

        let timeout = wake.map_or(INFINITE, |t| {
            t.saturating_duration_since(Instant::now())
                .min(Duration::from_secs(60))
                .as_millis() as u32
        });
        let ready = |next: Option<Instant>| next.is_some_and(|t| t <= Instant::now());
        let any_ready = ready(state.prefs.as_ref().and_then(|p| p.next_paint()))
            || ready(state.library.as_ref().and_then(|l| l.next_paint()))
            || state.views.iter().any(|v| ready(v.next_paint()));
        if !any_ready {
            // SAFETY: waits for input or the next scheduled repaint.
            unsafe { MsgWaitForMultipleObjects(None, false, timeout, QS_ALLINPUT) };
        }
    }
}

fn open_editor_view(
    gpu: &gfx::Gpu,
    fonts: &Option<std::rc::Rc<Fonts>>,
    open: &Arc<AtomicUsize>,
    config: &Config,
    state: &mut LoopState,
    (img, cut): (Image, Cut),
    clicked: Instant,
) {
    let panel = config.frame.enabled;
    let outer = place::placement(&img, config.palette.len(), panel);
    let opened = (clicked, std::mem::replace(&mut state.cold, false));
    match View::open(gpu, img, fonts.clone(), config, outer, opened) {
        Ok(mut v) => {
            v.ed.doc.mask.cut = cut;
            open.fetch_add(1, Ordering::SeqCst);
            state.views.push(v);
        }
        Err(e) => {
            if let Some(p) = &config.problem {
                let what = place::pick("เปิดหน้าต่าง editor ไม่ได้", "The editor window could not open");
                p(format!("{what}: {}", e.message()));
            }
        }
    }
}

fn drain_cmds(
    rx: &Receiver<Cmd>,
    gpu: &gfx::Gpu,
    fonts: &Option<std::rc::Rc<Fonts>>,
    open: &Arc<AtomicUsize>,
    config: &mut Config,
    state: &mut LoopState,
) {
    while let Ok(cmd) = rx.try_recv() {
        match cmd {
            Cmd::OpenEditor(img, clicked) => {
                // Undo the pre-increment from `Editors::open`; `open_editor_view` increments on Ok.
                open.fetch_sub(1, Ordering::SeqCst);
                open_editor_view(gpu, fonts, open, config, state, img, clicked);
            }
            Cmd::OpenPrefs { page, host, opened } => {
                if let Some(existing) = state.prefs.as_mut() {
                    existing.focus();
                } else {
                    let is_cold = std::mem::replace(&mut state.cold, false);
                    match PrefsView::open(
                        gpu,
                        page,
                        *host,
                        (opened, is_cold),
                        config.report.clone(),
                    ) {
                        Ok(pv) => state.prefs = Some(pv),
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
            Cmd::OpenLibrary(host) => {
                if let Some(existing) = state.library.as_mut() {
                    existing.focus(*host);
                } else {
                    state.cold = false;
                    match LibraryView::open(gpu, *host) {
                        Ok(lv) => state.library = Some(lv),
                        Err(e) => {
                            if let Some(p) = &config.problem {
                                let what = place::pick(
                                    "เปิดหน้าคลังงานไม่ได้",
                                    "The Library window could not open",
                                );
                                p(format!("{what}: {}", e.message()));
                            }
                        }
                    }
                }
            }
            Cmd::UpdateConfig(new_cfg) => {
                *config = *new_cfg;
                for v in state.views.iter_mut() {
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
