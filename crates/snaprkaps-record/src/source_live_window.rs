//! The windows of the live tests: one colour inside, on a thread of their own.

use std::sync::mpsc;
use std::time::Duration;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, HBRUSH, PAINTSTRUCT,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_core::w;

/// The colour of the test windows, as BGR.
pub(super) const INSIDE: [u8; 3] = [200, 0, 200];

fn inside() -> COLORREF {
    let [b, g, r] = INSIDE.map(u32::from);
    COLORREF(r | g << 8 | b << 16)
}

/// A plain window with a title bar on a thread of its own, as a drag blocks that thread. A `slow`
/// one takes 200 ms to draw.
pub(super) fn window(slow: bool) -> HWND {
    unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        if m == WM_DESTROY {
            // SAFETY: ends this window's own thread.
            unsafe { PostQuitMessage(0) };
        }
        // SAFETY: our own window; painting starts and ends here.
        unsafe {
            if m == WM_PAINT && GetWindowLongPtrW(h, GWLP_USERDATA) == 1 {
                std::thread::sleep(Duration::from_millis(200));
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                let brush = CreateSolidBrush(inside());
                FillRect(dc, &ps.rcPaint, brush);
                let _ = DeleteObject(brush.into());
                let _ = EndPaint(h, &ps);
                return LRESULT(0);
            }
            DefWindowProcW(h, m, w, l)
        }
    }
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        let name = if slow {
            w!("SnaprKapsSlow")
        } else {
            w!("SnaprKapsPlain")
        };
        // SAFETY: a window class and window of our own; messages stay on this thread.
        unsafe {
            let class = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hbrBackground: if slow {
                    HBRUSH::default()
                } else {
                    CreateSolidBrush(inside())
                },
                hCursor: LoadCursorW(None, IDC_ARROW).expect("arrow"),
                lpszClassName: name,
                ..Default::default()
            };
            RegisterClassW(&class);
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST,
                name,
                w!("SnaprKaps test"),
                WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                300,
                200,
                800,
                600,
                None,
                None,
                None,
                None,
            )
            .expect("window");
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, isize::from(slow));
            tell.send(hwnd.0 as isize).expect("test is waiting");
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                DispatchMessageW(&msg);
            }
        }
    });
    HWND(told.recv().expect("window") as *mut _)
}

pub(super) fn colour_at(bgra: &[u8], w: u32, x: i32, y: i32) -> [u8; 3] {
    let i = (y as usize * w as usize + x as usize) * 4;
    [bgra[i], bgra[i + 1], bgra[i + 2]]
}
