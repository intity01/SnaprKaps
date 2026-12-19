//! The title bar of Settings and of the editor, one frosted band: the bear at the left and the
//! window's name in the middle. Windows still draws and runs the three buttons at the right,
//! moves the window and resizes it.

use std::cell::Cell;

use egui::emath::GuiRounding;
use egui::{pos2, vec2, Align2, Color32, ColorImage, Rect, TextureHandle, TextureOptions};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmDefWindowProc, DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_COLOR_DEFAULT,
};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::HiDpi::GetSystemMetricsForDpi;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::prefs_ui::fonts::semibold;
use crate::{tokens, win};

/// Win32 `MARGINS`, in pixels. The `windows` crate has it, and the function below, only under a
/// feature this workspace does not enable.
#[repr(C)]
struct Margins {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmExtendFrameIntoClientArea(hwnd: HWND, margins: *const Margins) -> windows::core::HRESULT;
}

/// The title bar's height in points.
pub const HEIGHT: f32 = 34.0;

/// The middle of Windows' own buttons, which the bear and the name line up with.
const BUTTONS_MIDDLE: f32 = 15.0;

/// The bear head drawn for each size it can show at (16 points at 100, 125, 150 and 200%).
const LOGOS: [(usize, &str); 4] = [
    (16, include_str!("../../../assets/icon/snaprkaps-16.svg")),
    (20, include_str!("../../../assets/icon/snaprkaps-20.svg")),
    (24, include_str!("../../../assets/icon/snaprkaps-24.svg")),
    (32, include_str!("../../../assets/icon/snaprkaps-32.svg")),
];

thread_local! {
    /// The editor windows' shared procedure, which `band_proc` passes everything else to.
    static NEXT: Cell<isize> = const { Cell::new(0) };
}

/// Keeps the window from filling the screen: its content has one width. The maximise button goes
/// grey, and a double click on the title or a drag to the screen's top does nothing.
pub fn no_maximise(hwnd: HWND) {
    // SAFETY: plain style change on our own live window.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, style & !(WS_MAXIMIZEBOX.0 as isize));
    }
}

/// Gives the title bar's area to the window's content. `false` leaves the normal title bar.
pub fn take_over(hwnd: HWND) -> bool {
    // SAFETY: our own live window on its own thread; the replacement procedure is static and
    // passes on what it does not handle to the one it replaces.
    unsafe {
        if !extend(hwnd, win::dpi(hwnd)) {
            return false;
        }
        let old = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, band_proc as *const () as isize);
        if old == 0 {
            return false;
        }
        NEXT.set(old);
        // No colour of its own over the glass.
        let none = DWMWA_COLOR_DEFAULT;
        let none = std::ptr::from_ref(&none).cast();
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, none, 4);
        // Windows asks for the frame's size again.
        let flags = SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, flags);
    }
    true
}

/// Windows draws its buttons over the top `HEIGHT` of the client area.
fn extend(hwnd: HWND, dpi: u32) -> bool {
    let margins = Margins {
        left: 0,
        right: 0,
        top: (HEIGHT * dpi as f32 / 96.0).ceil() as i32,
        bottom: 0,
    };
    // SAFETY: our own live window; `margins` outlives the call.
    unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) }.is_ok()
}

/// The resize border above the client area, in pixels.
fn border(hwnd: HWND) -> i32 {
    let dpi = win::dpi(hwnd);
    // SAFETY: plain metric queries.
    unsafe {
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

extern "system" fn band_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let mut out = LRESULT(0);
    // SAFETY: passing on our own window's message; Windows answers here for its buttons.
    if unsafe { DwmDefWindowProc(hwnd, msg, wp, lp, &mut out) }.as_bool() {
        return out;
    }
    match msg {
        WM_NCCALCSIZE if wp.0 != 0 => {
            // SAFETY: with wParam set, lParam is an NCCALCSIZE_PARAMS for this call; the default
            // handler sets the side borders, then the top goes back to the window's edge.
            unsafe {
                let size = lp.0 as *mut NCCALCSIZE_PARAMS;
                let top = (*size).rgrc[0].top;
                DefWindowProcW(hwnd, msg, wp, lp);
                // A maximized window hangs over the screen by its border.
                let over = if IsZoomed(hwnd).as_bool() {
                    border(hwnd)
                } else {
                    0
                };
                (*size).rgrc[0].top = top + over;
            }
            LRESULT(0)
        }
        WM_NCHITTEST => {
            // SAFETY: plain queries on our own window.
            let (hit, y, zoomed) = unsafe {
                let mut at = POINT {
                    x: i32::from((lp.0 & 0xFFFF) as u16 as i16),
                    y: i32::from(((lp.0 >> 16) & 0xFFFF) as u16 as i16),
                };
                let _ = ScreenToClient(hwnd, &mut at);
                let hit = DefWindowProcW(hwnd, msg, wp, lp);
                (hit, at.y, IsZoomed(hwnd).as_bool())
            };
            let band = (HEIGHT * win::dpi(hwnd) as f32 / 96.0) as i32;
            LRESULT(hit_test(hit.0 as i32, y, band, border(hwnd), zoomed) as isize)
        }
        _ => {
            if msg == WM_DPICHANGED {
                extend(hwnd, (wp.0 & 0xFFFF) as u32);
            }
            let next = NEXT.get();
            // SAFETY: `next` is the procedure this one replaced (the null option is refused by
            // Windows and cannot happen: it is set before any message can arrive here).
            unsafe {
                let next = std::mem::transmute::<isize, WNDPROC>(next);
                CallWindowProcW(next, hwnd, msg, wp, lp)
            }
        }
    }
}

/// What the pointer is on at `y` pixels below the window's top edge.
fn hit_test(default: i32, y: i32, band: i32, border: i32, zoomed: bool) -> u32 {
    match default as u32 {
        HTCLIENT if y < border && !zoomed => HTTOP,
        HTLEFT if y < border => HTTOPLEFT,
        HTRIGHT if y < border => HTTOPRIGHT,
        HTCLIENT if y < band => HTCAPTION,
        other => other,
    }
}

/// A see-through white for the glass band: it adds `shown` (0 to 255, as it ends up on screen)
/// and lets `1 - alpha` of the glass through. The renderer works in linear light and multiplies
/// by the alpha once more, so both are undone here.
pub fn over_glass(shown: u8, alpha: u8) -> Color32 {
    let light = egui::ecolor::linear_f32_from_gamma_u8(shown) * 255.0 / f32::from(alpha.max(1));
    let c = egui::ecolor::gamma_u8_from_linear_f32(light);
    Color32::from_rgba_premultiplied(c, c, c, alpha)
}

/// 8% white over Mica lifts the band to the board's lighter glass.
pub fn veil() -> Color32 {
    over_glass(20, 20)
}

/// Draws the bear and the section's name over the top of `r`.
pub fn draw(ui: &egui::Ui, r: Rect, title: &str) {
    let middle = r.top() + BUTTONS_MIDDLE;
    bear(ui, pos2(r.left() + 20.0, middle), 16.0);
    let text = egui::WidgetText::from(semibold(ui, title, 13.0)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let at = Align2::CENTER_CENTER.anchor_size(pos2(r.center().x, middle), text.size());
    ui.painter().galley(at.min, text, tokens::TEXT);
}

/// The bear, `side` points wide, on whole pixels.
pub fn bear(ui: &egui::Ui, middle: egui::Pos2, side: f32) {
    let Some(logo) = logo(ui.ctx()) else { return };
    let at = Rect::from_center_size(middle, vec2(side, side));
    let at = at.round_to_pixels(ui.ctx().pixels_per_point());
    // Without the texture's empty border.
    let edge = 1.0 / logo.size_vec2().x;
    let uv = Rect::from_min_max(pos2(edge, edge), pos2(1.0 - edge, 1.0 - edge));
    ui.painter().image(logo.id(), at, uv, Color32::WHITE);
}

/// The bear, as sharp as the screen allows at the title's size.
fn logo(ctx: &egui::Context) -> Option<TextureHandle> {
    let wanted = (16.0 * ctx.pixels_per_point()).round() as usize;
    let &(side, svg) = LOGOS
        .iter()
        .find(|(s, _)| *s >= wanted)
        .unwrap_or(&LOGOS[3]);
    let id = egui::Id::new(("bear", side));
    if let Some(held) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(held);
    }
    let image = pixels(svg, side)?;
    let options = if side == wanted {
        TextureOptions::NEAREST
    } else {
        TextureOptions::LINEAR
    };
    let texture = ctx.load_texture("bear", image, options);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

/// The small logos are drawn as one-colour rectangles on a pixel grid; this fills them in,
/// one empty pixel from the edge: beyond a texture's edge the renderer blends in white.
fn pixels(svg: &str, side: usize) -> Option<ColorImage> {
    let mut image = ColorImage::new([side + 2, side + 2], Color32::TRANSPARENT);
    for rect in svg.split("<rect ").skip(1) {
        let value = |key: &str| {
            let rest = rect.split_once(&format!("{key}=\""))?.1;
            rest.split_once('"').map(|(v, _)| v)
        };
        let number = |key: &str| value(key)?.parse::<usize>().ok();
        let (x, y) = (number("x")?, number("y")?);
        let (w, h) = (number("width")?, number("height")?);
        let fill = Color32::from_hex(value("fill")?).ok()?;
        for y in y..(y + h).min(side) {
            for x in x..(x + w).min(side) {
                image[(x + 1, y + 1)] = fill;
            }
        }
    }
    Some(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bear_size_draws_in_the_accent() {
        for (side, svg) in LOGOS {
            let image = pixels(svg, side).expect("a pixel-grid logo");
            let yellow = image.pixels.iter().filter(|c| **c == tokens::ACCENT);
            assert!(yellow.count() > side, "{side}");
        }
    }

    #[test]
    fn the_band_moves_the_window_and_its_top_edge_resizes_it() {
        let client = HTCLIENT as i32;
        assert_eq!(hit_test(client, 2, 34, 8, false), HTTOP);
        assert_eq!(hit_test(client, 2, 34, 8, true), HTCAPTION);
        assert_eq!(hit_test(client, 20, 34, 8, false), HTCAPTION);
        assert_eq!(hit_test(client, 60, 34, 8, false), HTCLIENT);
        assert_eq!(hit_test(HTLEFT as i32, 20, 34, 8, false), HTLEFT);
        assert_eq!(hit_test(HTLEFT as i32, 2, 34, 8, false), HTTOPLEFT);
    }

    #[test]
    fn the_settings_window_cannot_be_maximised() {
        let hwnd = win::create("test", windows::Win32::Foundation::RECT::default()).unwrap();
        no_maximise(hwnd);
        // SAFETY: the hidden window made above, on this thread.
        let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
        // SAFETY: as above; it is not used afterwards.
        let _ = unsafe { DestroyWindow(hwnd) };
        win::forget(hwnd);
        assert_eq!(style & WS_MAXIMIZEBOX.0, 0);
        assert_ne!(style & WS_MINIMIZEBOX.0, 0);
        assert_ne!(style & WS_THICKFRAME.0, 0);
    }
}
