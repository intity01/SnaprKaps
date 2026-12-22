//! Records a real window of our own, with stripes one pixel wide: any scaling shows at once.

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateBitmap, CreatePatternBrush};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

use super::*;
use crate::mp4_types::ComGuard;

struct Striped(HWND);

impl Striped {
    fn new(w: i32, h: i32) -> Option<Self> {
        unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
            // SAFETY: passes on what Windows sent.
            unsafe { DefWindowProcW(h, m, w, l) }
        }
        let rows = [0x55u16.to_le(); 8];
        // SAFETY: the bitmap copies `rows`; the brush belongs to the class, which lives as long as
        // the process; registering the class again only fails.
        unsafe {
            let bits = CreateBitmap(8, 8, 1, 1, Some(rows.as_ptr().cast()));
            let class = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hbrBackground: CreatePatternBrush(bits),
                lpszClassName: w!("SnaprKapsStriped"),
                ..Default::default()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                w!("SnaprKapsStriped"),
                w!("stripes"),
                WS_POPUP,
                40,
                40,
                w,
                h,
                None,
                None,
                None,
                None,
            )
            .ok()?;
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            Some(Self(hwnd))
        }
    }

    fn resize(&self, w: i32, h: i32) {
        let keep = SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER;
        // SAFETY: our own live window.
        unsafe { SetWindowPos(self.0, None, 0, 0, w, h, keep) }.expect("resize");
    }

    /// Lets the window paint and the capture catch up.
    fn settle(&self, source: &mut CaptureSource, buf: &mut [u8]) {
        let until = Instant::now() + Duration::from_millis(400);
        while Instant::now() < until {
            let mut msg = MSG::default();
            // SAFETY: a local message, on the thread that owns the window.
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    DispatchMessageW(&msg);
                }
            }
            source.poll_latest(buf).expect("poll");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Striped {
    fn drop(&mut self) {
        // SAFETY: our own window, destroyed once, on its own thread.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// Every pixel is black or white and differs from the one beside it.
fn sharp(bgra: &[u8], w: u32) -> bool {
    bgra.chunks_exact(w as usize * 4).all(|row| {
        let g: Vec<u8> = row.chunks_exact(4).map(|p| p[1]).collect();
        g.iter().all(|v| *v == 0 || *v == 255) && g.windows(2).all(|p| p[0] != p[1])
    })
}

/// Feeds reads of (place on the window, place on the screen) and returns where each is drawn.
fn followed(state: &mut PointerState, moving: bool, w: u32, reads: &[(i32, i32)]) -> Vec<i32> {
    let read = |x, screen| {
        Some(crate::pointer::Pointer {
            x,
            y: 12,
            shape: 9,
            screen: (screen, 12),
        })
    };
    let drawn = |(x, screen): &(i32, i32)| state.follow(read(*x, *screen), moving, (w, 600));
    reads
        .iter()
        .map(drawn)
        .map(|p| p.expect("over the window").x)
        .collect()
}

#[test]
fn the_pointer_keeps_its_hold_on_a_dragged_window() {
    let mut state = PointerState::default();
    let still = [(90, 390), (100, 400), (100, 400)];
    assert_eq!(followed(&mut state, false, 800, &still), [90, 100, 100]);
    // The first read of the drag is late already, and so are those at a steady speed.
    let dragged = [(104, 404), (140, 480), (140, 556), (140, 632), (97, 600)];
    assert_eq!(followed(&mut state, true, 800, &dragged), [100; 5]);
    assert_eq!(state.follow(None, true, (800, 600)).map(|p| p.x), Some(100));
    assert_eq!(followed(&mut state, false, 800, &[(5, 700)]), [5], "let go");
}

#[test]
fn the_pointer_takes_hold_again_when_a_maximised_window_is_dragged() {
    let mut state = PointerState::default();
    followed(&mut state, false, 1920, &[(900, 900), (900, 900)]);
    assert_eq!(followed(&mut state, true, 1920, &[(900, 903)]), [900]);
    // The old size is back in full flight: slower reads are nearer the truth, faster ones not.
    let reads = [
        (430, 960),
        (380, 970),
        (377, 974),
        (455, 1060),
        (375, 1060),
        (375, 1060),
    ];
    assert_eq!(
        followed(&mut state, true, 800, &reads),
        [430, 430, 377, 377, 377, 375]
    );
    assert_eq!(
        followed(&mut state, true, 800, &[(460, 1150)]),
        [375],
        "still held"
    );
}

#[test]
fn a_new_window_size_is_shown_once_it_holds() {
    let ms = |n: i64| n * 10_000;
    let mut gate = SizeGate::default();
    assert!(gate.arrived((800, 600), ms(0)), "the first picture");
    assert!(gate.arrived((800, 600), ms(16)));
    // Maximised: the pictures of the first 300 ms at the new size are kept back. In a test clip
    // they still showed the old window 250 ms after the size changed.
    assert!(!gate.arrived((1920, 1032), ms(33)));
    assert!(!gate.arrived((1920, 1032), ms(283)));
    assert!(gate.waiting());
    assert!(gate.arrived((1920, 1032), ms(333)), "300 ms later");
    assert!(gate.arrived((1920, 1032), ms(350)));
    // A size that keeps changing waits from its last change; no newer picture shows the held one.
    assert!(!gate.arrived((1000, 700), ms(400)));
    assert!(!gate.arrived((1100, 700), ms(450)));
    assert!(!gate.idle(ms(700)));
    assert!(gate.idle(ms(750)));
    // Going back to the size shown is at once.
    assert!(!gate.arrived((900, 700), ms(800)));
    assert!(gate.arrived((1100, 700), ms(810)));
    assert!(!gate.waiting());
}

#[test]
fn a_new_frame_pool_never_shrinks_a_side() {
    let size = |w, h| SizeInt32 {
        Width: w,
        Height: h,
    };
    // Wider on a larger screen, but lower than the first screen.
    let grown = larger(size(1920, 1080), size(2000, 800));
    assert_eq!((grown.Width, grown.Height), (2000, 1080));
}

#[test]
fn a_window_stays_sharp_whatever_its_size() {
    // Held as the recorder does: another test ending its own COM would pull it from under us.
    let _com = ComGuard::init().expect("com");
    for (w, h) in [(400, 300), (401, 300), (400, 301), (401, 301)] {
        for on_card in [false, true] {
            let Some(window) = Striped::new(w, h) else {
                return;
            };
            let hwnd = window.0 .0 as isize;
            let Ok(mut source) = CaptureSource::open(RecordTarget::Window { hwnd }) else {
                return;
            };
            assert_eq!((source.width, source.height), (400, 300));
            let mut buf = vec![0u8; 400 * 300 * 4];
            if on_card {
                source.convert_on_card();
            }
            window.settle(&mut source, &mut buf);
            assert_eq!(source.nv12(&mut Vec::new()), on_card, "{w}x{h}");
            source.fetch(&mut buf).expect("fetch");
            assert!(sharp(&buf, 400), "{w}x{h} on card: {on_card}");
        }
    }
}

#[test]
fn a_window_that_changes_size_still_fits_and_comes_back_sharp() {
    let _com = ComGuard::init().expect("com");
    let Some(window) = Striped::new(400, 300) else {
        return;
    };
    let hwnd = window.0 .0 as isize;
    let Ok(mut source) = CaptureSource::open(RecordTarget::Window { hwnd }) else {
        return;
    };
    source.convert_on_card();
    let mut buf = vec![0u8; 400 * 300 * 4];
    window.settle(&mut source, &mut buf);
    assert!(source.nv12(&mut Vec::new()));

    window.resize(800, 300);
    window.settle(&mut source, &mut buf);
    assert!(
        !source.nv12(&mut Vec::new()),
        "a scaled picture is made here"
    );
    source.fetch(&mut buf).expect("fetch");
    // Twice as wide, so it fills half the height, with dark bars.
    let at = |x: usize, y: usize| buf[(y * 400 + x) * 4 + 1];
    let bar = at(200, 10);
    assert!((0..400).all(|x| at(x, 10) == bar) && bar < 40);
    assert!((0..400).any(|x| at(x, 150) != bar));

    window.resize(400, 300);
    window.settle(&mut source, &mut buf);
    assert!(source.nv12(&mut Vec::new()));
    source.fetch(&mut buf).expect("fetch");
    assert!(sharp(&buf, 400));
}
