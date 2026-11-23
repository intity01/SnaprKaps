//! Mouse cursors: the system ones, plus an open hand (the image can be grabbed) and a closed
//! hand (it is being dragged), which Windows does not have.

use std::cell::OnceCell;
use std::ffi::c_void;

use windows::Win32::UI::WindowsAndMessaging::*;

/// 16×16 drawings, doubled to 32×32: `#` black, `.` white, space see-through.
const OPEN: [&str; 16] = [
    "       ##       ",
    "   ## #..###    ",
    "  #..##..#..#   ",
    "  #..##..#..# # ",
    "   #..#..#..##.#",
    "   #..#..#..#..#",
    " ## #.......#..#",
    "#..##..........#",
    "#...#.........# ",
    " #............# ",
    "  #...........# ",
    "  #..........#  ",
    "   #.........#  ",
    "    #.......#   ",
    "     #......#   ",
    "     #......#   ",
];

const CLOSED: [&str; 16] = [
    "                ",
    "                ",
    "                ",
    "                ",
    "    ## ## ##    ",
    "   #..#..#..##  ",
    "   #........#.# ",
    "    #..........#",
    "   ##..........#",
    "  #............#",
    "  #...........# ",
    "   #..........# ",
    "    #.........# ",
    "     #.......#  ",
    "      #......#  ",
    "      #......#  ",
];

/// The AND and XOR planes of a 32×32 monochrome cursor (rows of 4 bytes, high bit first).
pub fn planes(art: &[&str; 16]) -> ([u8; 128], [u8; 128]) {
    let mut and = [0xFFu8; 128];
    let mut xor = [0u8; 128];
    for (y, row) in art.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let (px, py) = (x * 2 + dx, y * 2 + dy);
                let (byte, bit) = (py * 4 + px / 8, 0x80u8 >> (px % 8));
                match ch {
                    '#' => and[byte] &= !bit,
                    '.' => {
                        and[byte] &= !bit;
                        xor[byte] |= bit;
                    }
                    _ => {}
                }
            }
        }
    }
    (and, xor)
}

fn make(art: &[&str; 16]) -> Option<HCURSOR> {
    let (and, xor) = planes(art);
    // SAFETY: both planes are 32×32 bits, as the size passed says; the cursor lives for the
    // rest of the thread (it is cached and never destroyed).
    unsafe {
        CreateCursor(
            None,
            16,
            16,
            32,
            32,
            and.as_ptr() as *const c_void,
            xor.as_ptr() as *const c_void,
        )
    }
    .ok()
}

thread_local! {
    static HANDS: OnceCell<(Option<HCURSOR>, Option<HCURSOR>)> = const { OnceCell::new() };
}

fn system(id: windows::core::PCWSTR) -> Option<HCURSOR> {
    // SAFETY: loading a system cursor by id.
    unsafe { LoadCursorW(None, id) }.ok()
}

/// The Win32 cursor for an egui cursor icon.
pub fn cursor(icon: egui::CursorIcon) -> Option<HCURSOR> {
    use egui::CursorIcon as C;
    let id = match icon {
        C::Grab | C::Grabbing => {
            let (open, closed) = HANDS.with(|h| *h.get_or_init(|| (make(&OPEN), make(&CLOSED))));
            let hand = if icon == C::Grab { open } else { closed };
            return hand.or_else(|| system(IDC_HAND));
        }
        C::Text => IDC_IBEAM,
        C::Crosshair => IDC_CROSS,
        C::PointingHand => IDC_HAND,
        C::Move | C::AllScroll => IDC_SIZEALL,
        C::NotAllowed | C::NoDrop => IDC_NO,
        C::Wait | C::Progress => IDC_WAIT,
        C::ResizeHorizontal | C::ResizeEast | C::ResizeWest | C::ResizeColumn => IDC_SIZEWE,
        C::ResizeVertical | C::ResizeNorth | C::ResizeSouth | C::ResizeRow => IDC_SIZENS,
        C::ResizeNeSw | C::ResizeNorthEast | C::ResizeSouthWest => IDC_SIZENESW,
        C::ResizeNwSe | C::ResizeNorthWest | C::ResizeSouthEast => IDC_SIZENWSE,
        _ => IDC_ARROW,
    };
    system(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drawings_are_16_by_16() {
        for art in [&OPEN, &CLOSED] {
            assert!(art.iter().all(|r| r.chars().count() == 16));
        }
    }

    #[test]
    fn planes_mark_outline_fill_and_see_through() {
        let (and, xor) = planes(&OPEN);
        // Row 0, column 7 is '#': pixels 14 and 15 of rows 0 and 1 are black.
        assert_eq!(and[1] & 0b11, 0);
        assert_eq!(xor[1] & 0b11, 0);
        // Row 1, column 8 is '.': pixels 16-17 of row 2 are white.
        assert_eq!(and[2 * 4 + 2] & 0xC0, 0);
        assert_eq!(xor[2 * 4 + 2] & 0xC0, 0xC0);
        // The top-left corner is see-through.
        assert_eq!((and[0] & 0x80, xor[0] & 0x80), (0x80, 0));
    }
}
