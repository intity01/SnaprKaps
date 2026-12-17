//! The toast after a capture: a thumbnail in the bottom-right corner of the monitor where the
//! selection ended. It never takes focus, is left out of captures, hides after a few seconds
//! (not while the pointer is on it), and a click opens the image in the editor. After the
//! editor saves a file, the toast shows that file instead and a click opens it or its folder.
//! While the pointer is on any toast, a button in its corner closes it; so does a right click.
//!
//! Plain GDI on the UI thread, so nothing of the editor or egui loads until the first click.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use snaprkaps_settings::NoticeClick;

use snaprkaps_annotate::Image;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

use crate::toast_draw::place;

/// How long the toast stays up when the pointer is not on it.
const SHOW_MS: u32 = 4000;
const HIDE_TIMER: usize = 1;
const FADE_TIMER: usize = 2;

struct State {
    owner: HWND,
    clicked_msg: u32,
    /// Shared with the app's "last capture", so one capture is held only once.
    image: Option<Rc<Image>>,
    /// What a click opens, when that is not the picture shown (a framed capture).
    opens: Option<Rc<Image>>,
    /// The file the editor saved, when this toast is for one.
    saved: Option<PathBuf>,
    /// A click on the saved file opens it instead of showing it in Explorer.
    saved_opens_file: bool,
    notice: Option<(String, String)>,
    hover: bool,
    /// The pointer is on the close button.
    over_close: bool,
    fade: Option<crate::fade_win::WinFade>,
}

#[path = "toast_proc.rs"]
mod proc;
use proc::wndproc;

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
                lpszClassName: w!("SnaprKaps.toast"),
                ..Default::default()
            };
            RegisterClassExW(&class);
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                w!("SnaprKaps.toast"),
                w!("SnaprKaps"),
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
        crate::host::exclude_from_capture(hwnd);
        STATE.with(|s| {
            *s.borrow_mut() = Some(State {
                owner,
                clicked_msg,
                image: None,
                opens: None,
                saved: None,
                saved_opens_file: false,
                notice: None,
                hover: false,
                over_close: false,
                fade: None,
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

    /// Shows a saved screenshot or clip: its thumbnail, name and folder. A click opens what
    /// Settings > Record > "Clicking the notice" says: the file, or its folder in Explorer.
    pub fn show_saved(&self, image: Image, path: PathBuf, at: POINT, click: NoticeClick) {
        self.present(Rc::new(image), Some(path), at);
        with_state(|s| s.saved_opens_file = notice_opens_file(click));
    }

    pub fn show_notice(&self, title: impl Into<String>, body: impl Into<String>, at: POINT) {
        self.show_with(crate::toast_draw::place_notice(at), |s| {
            s.notice = Some((title.into(), body.into()));
        });
    }

    fn present(&self, image: Rc<Image>, saved: Option<PathBuf>, at: POINT) {
        self.show_with(place(&image, at, saved.is_some()), |s| {
            s.image = Some(image);
            s.saved = saved;
            s.saved_opens_file = false;
        });
    }

    fn show_with(&self, rect: RECT, fill: impl FnOnce(&mut State)) {
        let fade = crate::fade_win::WinFade::start_enter(
            self.hwnd,
            FADE_TIMER,
            rect,
            6,
            120.0,
            crate::host::system_animations(),
        );
        with_state(|s| {
            s.image = None;
            s.opens = None;
            s.saved = None;
            s.notice = None;
            s.hover = false;
            s.over_close = false;
            s.fade = fade;
            fill(s);
        });
        // SAFETY: repainting our own window and arming auto-hide timer.
        unsafe {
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
    crate::fade_win::cancel_timer_and_opaque(hwnd, FADE_TIMER);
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
        s.hover = false;
        s.fade = None;
    });
}

/// Whether clicking a saved file's notice opens the file (rather than its folder).
pub fn notice_opens_file(c: NoticeClick) -> bool {
    c == NoticeClick::Clip
}

/// An error from Windows with what to do about it.
pub fn with_next_step(error: &str) -> String {
    let e = error.to_ascii_lowercase();
    let step = if e.contains("80070005") || e.contains("access is denied") {
        "Windows does not let SnaprKaps write there. Choose another clips folder in Settings > Record."
    } else if e.contains("80070070") || e.contains("not enough space") {
        "The disk is full. Free some space, or choose another clips folder in Settings > Record."
    } else if e.contains("80070003") || e.contains("cannot find the path") {
        "The clips folder is missing. Choose another in Settings > Record."
    } else {
        "Try again. If it keeps happening, report it from Settings > About."
    };
    format!("{step}\n{error}")
}

#[cfg(test)]
mod notice_tests {
    use super::*;

    #[test]
    fn notice_click_follows_the_record_setting() {
        assert!(notice_opens_file(NoticeClick::Clip));
        assert!(!notice_opens_file(NoticeClick::Folder));
        let default = snaprkaps_settings::RecordOptions::default();
        assert!(notice_opens_file(default.notice_click));
    }

    #[test]
    fn notice_click_errors_say_what_to_do_next() {
        let full = with_next_step("There is not enough space on the disk. (0x80070070)");
        assert!(full.starts_with("The disk is full.") && full.contains("0x80070070"));
        assert!(with_next_step("odd").contains("Settings > About"));
    }
}
