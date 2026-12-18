//! For the ignored tests that need a real screen: a picture to stand behind the bars, and real
//! screen captures. Everything stays in memory unless `SNAPR_PREVIEW` names a folder.

use std::time::{Duration, Instant};

use snaprkaps_capture::{monitors, CaptureJob, Gpu};
use snaprkaps_core::{Point, Rect};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::{w, BOOL};

pub const W: i32 = 1400;
pub const H: i32 = 860;

/// A picture on the middle of the main screen, over everything else.
pub struct Scene {
    pub gpu: Gpu,
    hwnd: HWND,
    pub rect: Rect,
}

impl Scene {
    pub fn new() -> Self {
        monitors::enable_per_monitor_dpi();
        let (desktop, _) = monitors::current();
        let all = desktop.monitors();
        let m = all.iter().find(|m| m.primary).expect("main screen").rect;
        let at = (
            m.left + (m.width() - W) / 2,
            m.top + (m.height() - H).max(0) / 4,
        );
        let rect = Rect::from_size(at.0, at.1, W, H);
        let ex =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        // SAFETY: a plain window of our own, shown without taking focus.
        let hwnd = unsafe {
            let none = w!("");
            let (x, y) = at;
            CreateWindowExW(
                ex,
                w!("STATIC"),
                none,
                WS_POPUP,
                x,
                y,
                W,
                H,
                None,
                None,
                None,
                None,
            )
        }
        .expect("window");
        crate::rec::upload_bgra(hwnd, rect, &photo());
        // SAFETY: as above.
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWNOACTIVATE) };
        let gpu = Gpu::new().expect("device");
        wait(400);
        Self { gpu, hwnd, rect }
    }

    /// What a screen capture holds inside the picture's area, as BGRA.
    pub fn grab(&self) -> Vec<u8> {
        let (desktop, handles) = monitors::current();
        let job = CaptureJob::start(&self.gpu, &desktop, &handles, || {}).expect("capture");
        let canvas = job.finish(Duration::from_secs(3)).expect("frames");
        let part = self.rect.relative_to(desktop.origin());
        let part = snaprkaps_capture::readback::read_region(&self.gpu, &canvas, part);
        let part = part.expect("pixels");
        let v = part.view();
        let row = W as usize * 4;
        (0..H as usize)
            .flat_map(|y| v.data[y * v.stride..y * v.stride + row].iter().copied())
            .collect()
    }

    /// A capture must look like `clean` wherever `areas` are. Elsewhere the desktop may live
    /// its own life: the taskbar shows its previews over the lower edge of the picture.
    pub fn check_clean(&self, clean: &[u8], areas: &[Rect], name: &str) {
        let seen = self.grab();
        let spots: Vec<usize> = areas
            .iter()
            .flat_map(|r| changed(clean, &seen, *r))
            .collect();
        if !spots.is_empty() {
            keep(&seen, &format!("leak-{name}"));
        }
        let first = spots.first().map(|i| (i % W as usize, i / W as usize));
        let n = spots.len();
        assert_eq!(first, None, "{name} is in a capture: {n} pixels, the first");
    }

    /// Where a window stands in the picture.
    pub fn area(&self, hwnd: HWND) -> Rect {
        place(hwnd).relative_to(Point::new(self.rect.left, self.rect.top))
    }

    /// Captures `windows` on purpose, to prove that the check would see them. Returns the
    /// picture and how many of its pixels differ from `clean` inside each window.
    pub fn control(&self, windows: &[HWND], clean: &[u8], name: &str) -> Vec<usize> {
        for hwnd in windows {
            // SAFETY: our own windows.
            unsafe { SetWindowDisplayAffinity(*hwnd, WDA_NONE) }.expect("shown to captures");
        }
        wait(400);
        let seen = self.grab();
        keep(&seen, &format!("live-{name}"));
        let count = |hwnd: &HWND| changed(clean, &seen, self.area(*hwnd)).len();
        windows.iter().map(count).collect()
    }
}

impl Drop for Scene {
    fn drop(&mut self) {
        // SAFETY: our own window.
        let _ = unsafe { DestroyWindow(self.hwnd) };
    }
}

fn keep(picture: &[u8], name: &str) {
    if let Ok(dir) = std::env::var("SNAPR_PREVIEW") {
        let file = std::path::Path::new(&dir).join(format!("{name}.raw"));
        std::fs::write(file, picture).expect("written");
    }
}

/// Where a window stands on the desktop.
pub fn place(hwnd: HWND) -> Rect {
    let mut r = RECT::default();
    // SAFETY: plain query on our own window.
    unsafe { GetWindowRect(hwnd, &mut r) }.expect("place");
    Rect::new(r.left, r.top, r.right, r.bottom)
}

/// Part of the picture that the taskbar's previews do not reach.
pub const QUIET: Rect = Rect::new(0, 0, W, H - 100);

/// The pixels inside `r` that are not the same in two captures.
fn changed(a: &[u8], b: &[u8], r: Rect) -> Vec<usize> {
    (r.top.max(0)..r.bottom.min(H))
        .flat_map(|y| (r.left.max(0)..r.right.min(W)).map(move |x| (y * W + x) as usize))
        .filter(|i| a[i * 4..i * 4 + 4] != b[i * 4..i * 4 + 4])
        .collect()
}

/// Lets windows, timers and animations run for `ms`.
pub fn wait(ms: u64) {
    let end = Instant::now() + Duration::from_millis(ms);
    while Instant::now() < end {
        let mut msg = MSG::default();
        // SAFETY: the usual message loop of this thread.
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// This thread's visible windows of a class.
pub fn windows_of(class: &str) -> Vec<HWND> {
    unsafe extern "system" fn each(hwnd: HWND, out: LPARAM) -> BOOL {
        // SAFETY: `out` is the list given below, alive during the call.
        unsafe { &mut *(out.0 as *mut Vec<HWND>) }.push(hwnd);
        BOOL(1)
    }
    let mut all: Vec<HWND> = Vec::new();
    // SAFETY: the callback only runs during this call.
    unsafe {
        let _ = EnumThreadWindows(
            GetCurrentThreadId(),
            Some(each),
            LPARAM(&raw mut all as isize),
        );
    }
    let named = |hwnd: &HWND| {
        let mut name = [0u16; 64];
        // SAFETY: live buffer; plain queries on our own windows.
        let n = unsafe { GetClassNameW(*hwnd, &mut name) };
        // SAFETY: as above.
        let shown = unsafe { IsWindowVisible(*hwnd) }.as_bool();
        shown && String::from_utf16_lossy(&name[..n as usize]) == class
    };
    all.retain(named);
    all
}

fn photo() -> Vec<u8> {
    let given = std::env::var("SNAPR_PREVIEW")
        .ok()
        .and_then(|dir| std::fs::read(std::path::Path::new(&dir).join("photo.raw")).ok());
    given.unwrap_or_else(|| {
        (0..W * H)
            .flat_map(|i| match (i % W / 70 + i / W / 40) % 4 {
                0 => [120, 214, 250, 255],
                1 => [160, 90, 40, 255],
                2 => [250, 240, 235, 255],
                _ => [60, 40, 120, 255],
            })
            .collect()
    })
}
