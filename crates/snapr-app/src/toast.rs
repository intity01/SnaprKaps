//! The toast after a capture: a thumbnail in the bottom-right corner of the monitor where the
//! selection ended. It never takes focus, is left out of captures, hides after a few seconds
//! (not while the pointer is on it), and a click opens the image in the editor. After the
//! editor saves a file, the toast shows that file instead and a click shows it in Explorer.
//!
//! Plain GDI on the UI thread, so nothing of the editor or egui loads until the first click.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use snapr_annotate::Image;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

use crate::toast_draw::place;

/// How long the toast stays up when the pointer is not on it.
const SHOW_MS: u32 = 4000;
const HIDE_TIMER: usize = 1;
const WM_MOUSELEAVE: u32 = 0x02A3;

struct State {
    owner: HWND,
    clicked_msg: u32,
    /// Shared with the app's "last capture", so one capture is held only once.
    image: Option<Rc<Image>>,
    /// What a click opens, when that is not the picture shown (a framed capture).
    opens: Option<Rc<Image>>,
    /// The file the editor saved, when this toast is for one.
    saved: Option<PathBuf>,
    notice: Option<(String, String)>,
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
                opens: None,
                saved: None,
                notice: None,
                hover: false,
            })
        });
        Ok(Self { hwnd })
    }

    /// Shows `image` near the bottom-right of the work area of the monitor containing `at`,
    /// replacing any toast already up.
    pub fn show(&self, image: Rc<Image>, at: POINT) {
        self.present(image, None, at);
    }

    /// Like [`Toast::show`] with the framed picture, but a click opens `capture`, the same
    /// shot without its frame.
    pub fn show_framed(&self, framed: Image, capture: Rc<Image>, at: POINT) {
        self.present(Rc::new(framed), None, at);
        with_state(|s| s.opens = Some(capture));
    }

    /// Shows a file the editor saved: its thumbnail, name and folder. A click shows it in
    /// Explorer.
    pub fn show_saved(&self, image: Image, path: PathBuf, at: POINT) {
        self.present(Rc::new(image), Some(path), at);
    }

    pub fn show_notice(&self, title: impl Into<String>, body: impl Into<String>, at: POINT) {
        let rect = crate::toast_draw::place_notice(at);
        with_state(|s| {
            s.image = None;
            s.opens = None;
            s.saved = None;
            s.notice = Some((title.into(), body.into()));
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

    fn present(&self, image: Rc<Image>, saved: Option<PathBuf>, at: POINT) {
        let rect = place(&image, at, saved.is_some());
        with_state(|s| {
            s.image = Some(image);
            s.opens = None;
            s.saved = saved;
            s.notice = None;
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
    pub fn take_clicked(&self) -> Option<Rc<Image>> {
        STATE.with(|s| {
            s.borrow_mut().as_mut().and_then(|s| {
                let shown = s.image.take();
                s.opens.take().or(shown)
            })
        })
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
    with_state(|s| {
        s.image = None;
        s.opens = None;
        s.saved = None;
        s.notice = None;
    });
}

fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    // SAFETY: BeginPaint/EndPaint pair on our own window.
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    STATE.with(|s| {
        if let Some(s) = s.borrow().as_ref() {
            if let Some(img) = &s.image {
                crate::toast_draw::paint(hwnd, hdc, img, s.saved.as_deref());
            } else if let Some((title, body)) = &s.notice {
                crate::toast_draw::paint_notice(hwnd, hdc, title, body);
            }
        }
    });
    // SAFETY: ends the paint begun above.
    let _ = unsafe { EndPaint(hwnd, &ps) };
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
            let mut saved = None;
            with_state(|s| {
                saved = s.saved.take();
                target = (s.image.is_some() && saved.is_none()).then_some((s.owner, s.clicked_msg));
            });
            if let Some(path) = saved {
                crate::reveal::in_explorer(&path);
                with_state(|s| s.image = None);
            }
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
