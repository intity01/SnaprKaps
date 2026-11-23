//! The toast after a capture: a thumbnail in the bottom-right corner of the monitor where the
//! selection ended. It never takes focus, is left out of captures, hides after a few seconds
//! (not while the pointer is on it), and a click opens the image in the editor.
//!
//! Plain GDI on the UI thread, so nothing of the editor or egui loads until the first click.

use std::cell::RefCell;

use snapr_annotate::Image;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

/// How long the toast stays up when the pointer is not on it.
const SHOW_MS: u32 = 4000;
const HIDE_TIMER: usize = 1;
/// Largest thumbnail, in logical pixels, and the gap to the work-area edge.
const MAX_W: i32 = 280;
const MAX_H: i32 = 180;
const MARGIN: i32 = 16;
const WM_MOUSELEAVE: u32 = 0x02A3;

struct State {
    owner: HWND,
    clicked_msg: u32,
    image: Option<Image>,
    hover: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub struct Toast {
    hwnd: HWND,
}

impl Toast {
    /// Creates the (hidden) toast window. A click posts `clicked_msg` to `owner`.
    pub fn new(owner: HWND, clicked_msg: u32) -> windows_core::Result<Self> {
        // SAFETY: class registration and creation of our own popup with static strings.
        let hwnd = unsafe {
            let instance = GetModuleHandleW(None)?.into();
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(wndproc),
                hInstance: instance,
                hCursor: LoadCursorW(None, IDC_HAND).unwrap_or_default(),
                lpszClassName: w!("snapr.toast"),
                ..Default::default()
            };
            RegisterClassExW(&class);
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("snapr.toast"),
                w!("snapr"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            )?
        };
        // Keep the toast out of the next capture (and out of other screen recorders).
        // SAFETY: our own top-level window.
        let _ = unsafe { SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) };
        STATE.with(|s| {
            *s.borrow_mut() = Some(State {
                owner,
                clicked_msg,
                image: None,
                hover: false,
            })
        });
        Ok(Self { hwnd })
    }

    /// Shows `image` near the bottom-right of the work area of the monitor containing `at`,
    /// replacing any toast already up.
    pub fn show(&self, image: Image, at: POINT) {
        let rect = place(&image, at);
        with_state(|s| {
            s.image = Some(image);
            s.hover = false;
        });
        // SAFETY: moving, showing and repainting our own window without activating it.
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let _ = InvalidateRect(Some(self.hwnd), None, false);
            SetTimer(Some(self.hwnd), HIDE_TIMER, SHOW_MS, None);
        }
    }

    /// Hides the toast and forgets its image.
    pub fn hide(&self) {
        hide(self.hwnd);
    }

    /// The image of a toast that was clicked (the toast is hidden by then).
    pub fn take_clicked(&self) -> Option<Image> {
        STATE.with(|s| s.borrow_mut().as_mut().and_then(|s| s.image.take()))
    }
}

fn with_state(f: impl FnOnce(&mut State)) {
    STATE.with(|s| {
        if let Ok(mut s) = s.try_borrow_mut() {
            if let Some(s) = s.as_mut() {
                f(s);
            }
        }
    });
}

fn hide(hwnd: HWND) {
    // SAFETY: our own window and timer.
    unsafe {
        let _ = KillTimer(Some(hwnd), HIDE_TIMER);
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    with_state(|s| s.image = None);
}

/// Thumbnail size that fits `MAX_W` x `MAX_H` at the monitor's DPI, keeping the aspect.
pub fn thumb_size(w: u32, h: u32, dpi: u32) -> (i32, i32) {
    let max_w = MAX_W * dpi as i32 / 96;
    let max_h = MAX_H * dpi as i32 / 96;
    let (w, h) = (w.max(1) as f64, h.max(1) as f64);
    let k = (max_w as f64 / w).min(max_h as f64 / h).min(1.0);
    (
        ((w * k).round() as i32).max(1),
        ((h * k).round() as i32).max(1),
    )
}

fn place(img: &Image, at: POINT) -> RECT {
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: plain queries with valid out pointers.
    unsafe {
        let mon = MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(mon, &mut mi);
        let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
    }
    let (tw, th) = thumb_size(img.width, img.height, dx);
    let m = MARGIN * dx as i32 / 96;
    let work = mi.rcWork;
    RECT {
        left: work.right - m - tw,
        top: work.bottom - m - th,
        right: work.right - m,
        bottom: work.bottom - m,
    }
}

fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: BeginPaint/EndPaint pair on our own window; the DIB pointer and header are
    // valid for the StretchDIBits call.
    unsafe {
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(hwnd, &mut rc);
        STATE.with(|s| {
            let s = s.borrow();
            let Some(img) = s.as_ref().and_then(|s| s.image.as_ref()) else {
                return;
            };
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: img.width as i32,
                    biHeight: -(img.height as i32), // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            SetStretchBltMode(hdc, HALFTONE);
            let _ = SetBrushOrgEx(hdc, 0, 0, None);
            StretchDIBits(
                hdc,
                0,
                0,
                rc.right,
                rc.bottom,
                0,
                0,
                img.width as i32,
                img.height as i32,
                Some(img.data.as_ptr().cast()),
                &bmi,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        });
        // A thin border so a white capture still reads as a card.
        let pen = CreatePen(
            PS_SOLID,
            1,
            windows::Win32::Foundation::COLORREF(0x00F0_8A3D),
        );
        let old_pen = SelectObject(hdc, pen.into());
        let old_brush = SelectObject(hdc, GetStockObject(NULL_BRUSH));
        let _ = Rectangle(hdc, 0, 0, rc.right, rc.bottom);
        SelectObject(hdc, old_brush);
        SelectObject(hdc, old_pen);
        let _ = DeleteObject(pen.into());
        let _ = EndPaint(hwnd, &ps);
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => paint(hwnd),
        // Never take focus, even when clicked.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            let mut start = false;
            with_state(|s| {
                start = !s.hover;
                s.hover = true;
            });
            if start {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                // SAFETY: our own window and timer; `tme` is valid for the call.
                unsafe {
                    let _ = KillTimer(Some(hwnd), HIDE_TIMER);
                    let _ = TrackMouseEvent(&mut tme);
                }
            }
        }
        WM_MOUSELEAVE => {
            with_state(|s| s.hover = false);
            // SAFETY: our own window's timer.
            unsafe { SetTimer(Some(hwnd), HIDE_TIMER, SHOW_MS, None) };
        }
        WM_TIMER if wparam.0 == HIDE_TIMER => hide(hwnd),
        WM_LBUTTONUP => {
            let mut target = None;
            with_state(|s| target = s.image.is_some().then_some((s.owner, s.clicked_msg)));
            // SAFETY: our own window and timer.
            unsafe {
                let _ = KillTimer(Some(hwnd), HIDE_TIMER);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            if let Some((owner, m)) = target {
                // SAFETY: posting to our own main window.
                let _ = unsafe { PostMessageW(Some(owner), m, WPARAM(0), LPARAM(0)) };
            }
        }
        WM_RBUTTONUP => hide(hwnd),
        // SAFETY: default handling for everything else.
        _ => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::thumb_size;

    #[test]
    fn thumbnails_fit_and_keep_aspect() {
        assert_eq!(thumb_size(1920, 1080, 96), (280, 158));
        assert_eq!(thumb_size(1080, 1920, 96), (101, 180));
        assert_eq!(thumb_size(100, 50, 96), (100, 50)); // never enlarged
        assert_eq!(thumb_size(1920, 1080, 144), (420, 236));
        assert_eq!(thumb_size(5000, 1, 96), (280, 1));
    }
}
