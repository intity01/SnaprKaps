//! Records real windows while they are dragged and maximised. These take the mouse for some
//! seconds, so they run only by hand and only when nobody is using the computer.

use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetLastInputInfo, SendInput, INPUT, INPUT_0, INPUT_MOUSE, LASTINPUTINFO, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEINPUT, MOUSE_EVENT_FLAGS,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::*;
use crate::mp4_types::ComGuard;
use crate::pointer::{moving, pointer_over};
use window_for_test::{colour_at, window, INSIDE};

#[path = "source_live_window.rs"]
mod window_for_test;

fn assert_nobody_is_here() {
    let mut last = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: a local out-struct of the size given.
    let idle = unsafe {
        let _ = GetLastInputInfo(&mut last);
        GetTickCount().wrapping_sub(last.dwTime)
    };
    assert!(idle > 15_000, "the computer is in use ({idle} ms idle)");
}

fn button(flags: MOUSE_EVENT_FLAGS) {
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    // SAFETY: one local mouse event.
    unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
}

/// Puts the mouse back and lets the button go, also after a failure.
struct Mouse(POINT);

impl Mouse {
    fn take() -> Self {
        let mut at = POINT::default();
        // SAFETY: a local out-parameter.
        let _ = unsafe { GetCursorPos(&mut at) };
        Self(at)
    }

    fn go(x: i32, y: i32) {
        // SAFETY: plain numbers.
        let _ = unsafe { SetCursorPos(x, y) };
    }
}

impl Drop for Mouse {
    fn drop(&mut self) {
        button(MOUSEEVENTF_LEFTUP);
        Self::go(self.0.x, self.0.y);
    }
}

/// Drags the window by its title bar for three seconds and returns how many of the pictures had
/// the pointer more than four pixels from where it really holds the window: as drawn, and as read.
fn drag(
    hwnd: HWND,
    source: &mut CaptureSource,
    buf: &mut [u8],
    from: (i32, i32),
) -> (usize, usize) {
    Mouse::go(from.0, from.1);
    let rest = |source: &mut CaptureSource, buf: &mut [u8]| {
        for _ in 0..4 {
            std::thread::sleep(Duration::from_millis(33));
            source.poll_latest(buf).expect("poll");
        }
    };
    rest(source, buf);
    button(MOUSEEVENTF_LEFTDOWN);
    rest(source, buf);
    let (mut drawn, mut read) = (Vec::new(), Vec::new());
    let start = Instant::now();
    let mut next = Duration::ZERO;
    while start.elapsed() < Duration::from_millis(3600) {
        let t = start.elapsed().as_secs_f64();
        // Back and forth from a standstill, as a hand does, at up to 1750 pixels a second.
        let x = from.0 + ((1.0 - (t * 7.0).cos()) * 250.0) as i32;
        Mouse::go(x, from.1 + ((1.0 - (t * 5.0).cos()) * 60.0) as i32);
        if start.elapsed() >= next {
            next += Duration::from_millis(33);
            source.poll_latest(buf).expect("poll");
            // The first 600 ms hold the change of size.
            if t > 0.6 && moving(hwnd) {
                let (w, h) = source.shown_content;
                drawn.push(source.pointer.at.map(|p| (p.x, p.y)));
                read.push(pointer_over(hwnd, w, h).map(|p| (p.x, p.y)));
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    // The window catches up with a mouse that stands still: this is the true place.
    std::thread::sleep(Duration::from_millis(300));
    let (w, h) = source.shown_content;
    let real = pointer_over(hwnd, w, h)
        .map(|p| (p.x, p.y))
        .expect("over the window");
    button(MOUSEEVENTF_LEFTUP);
    assert!(drawn.len() > 60, "dragged for {} pictures", drawn.len());
    let away = |all: &[Option<(i32, i32)>]| {
        let near = |p: &(i32, i32)| (p.0 - real.0).abs() <= 4 && (p.1 - real.1).abs() <= 4;
        all.iter().filter(|p| !p.as_ref().is_some_and(near)).count()
    };
    println!(
        "true {real:?}, last drawn {:?}; of {} pictures away: drawn {}, read {}",
        drawn.last().expect("pictures"),
        drawn.len(),
        away(&drawn),
        away(&read)
    );
    (away(&drawn), away(&read))
}

#[test]
#[ignore = "takes the mouse and drags a window for ten seconds"]
fn live_the_pointer_is_still_on_a_dragged_window() {
    assert_nobody_is_here();
    let _com = ComGuard::init();
    let _mouse = Mouse::take();
    let hwnd = window(false);
    // Over the window from the start: the pointer alone must not count as the first picture.
    Mouse::go(700, 500);
    std::thread::sleep(Duration::from_millis(500));

    let mut source = CaptureSource::open(RecordTarget::Window {
        hwnd: hwnd.0 as isize,
    })
    .expect("open");
    let (w, h) = (source.width, source.height);
    let mut buf = vec![0u8; w as usize * h as usize * 4];
    source
        .wait_first_frame(Duration::from_secs(2), &mut buf)
        .expect("first frame");

    // The picture starts where the pointer is measured from: the inside begins at the same pixel.
    let (mut frame, mut inside) = (RECT::default(), POINT::default());
    // SAFETY: local out-parameters for our own window.
    unsafe {
        use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
        let out = (&mut frame as *mut RECT).cast();
        DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS, out, 16).expect("bounds");
        let _ = ClientToScreen(hwnd, &mut inside);
    }
    let (x, y) = (inside.x - frame.left, inside.y - frame.top);
    assert_eq!(colour_at(&buf, w, x + 40, y), INSIDE, "first row inside");
    assert_ne!(
        colour_at(&buf, w, x + 40, y - 1),
        INSIDE,
        "title bar above it"
    );

    let small = drag(
        hwnd,
        &mut source,
        &mut buf,
        (frame.left + 300, frame.top + 12),
    );
    // SAFETY: our own window.
    let _ = unsafe { ShowWindowAsync(hwnd, SW_MAXIMIZE) };
    std::thread::sleep(Duration::from_millis(600));
    source.poll_latest(&mut buf).expect("poll");
    let from_full = drag(hwnd, &mut source, &mut buf, (900, 12));
    // SAFETY: asks our own window to close.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    assert_eq!(small.0, 0, "dragged");
    // It takes hold again in full flight, so the first pictures may be off.
    assert!(
        from_full.0 <= 10,
        "dragged from full screen: {}",
        from_full.0
    );
}

/// A window that needs 200 ms to draw itself at a new size, as large apps do, and leaves the new
/// part undrawn until then.
#[test]
#[ignore = "maximises a window for ten seconds"]
fn live_a_maximised_window_is_never_half_drawn() {
    assert_nobody_is_here();
    let _com = ComGuard::init();
    let hwnd = window(true);
    // SAFETY: our own window.
    let show = |how| unsafe {
        let _ = ShowWindowAsync(hwnd, how);
    };
    show(SW_MAXIMIZE);
    std::thread::sleep(Duration::from_millis(1000));
    let target = RecordTarget::Window {
        hwnd: hwnd.0 as isize,
    };
    let mut source = CaptureSource::open(target).expect("open");
    let (w, h) = (source.width, source.height);
    let mut buf = vec![0u8; w as usize * h as usize * 4];
    source
        .wait_first_frame(Duration::from_secs(2), &mut buf)
        .expect("first frame");
    let (mut bad, mut full) = (0, 0);
    for _ in 0..6 {
        show(SW_RESTORE);
        std::thread::sleep(Duration::from_millis(700));
        source.poll_latest(&mut buf).expect("poll");
        show(SW_MAXIMIZE);
        let until = Instant::now() + Duration::from_millis(900);
        while Instant::now() < until {
            let new = source.poll_latest(&mut buf).expect("poll") == PollStatus::NewFrame;
            if new && source.shown_content == (w, h) {
                full += 1;
                let whole = [(2, 2), (9, 2), (2, 9), (9, 9)].iter().all(|(a, b)| {
                    colour_at(&buf, w, w as i32 * a / 10, h as i32 * b / 10) == INSIDE
                });
                bad += usize::from(!whole);
            }
            std::thread::sleep(Duration::from_millis(16));
        }
    }
    // SAFETY: asks our own window to close.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    println!("maximised pictures {full}, half drawn {bad}");
    assert!(full >= 6, "each time shown at least once: {full}");
    assert_eq!(bad, 0);
}
