use super::*;
use windows::Win32::UI::WindowsAndMessaging::{LoadCursorW, IDC_ARROW, IDC_IBEAM};

fn shot(bgra: Vec<u8>, width: u32, height: u32) -> Shot {
    Shot {
        shape: 1,
        width,
        height,
        hot_x: 0,
        hot_y: 0,
        bgra,
    }
}

#[test]
fn pointer_cover_comes_from_black_and_white() {
    // Solid white, see-through, half-covered black, and a pixel that turns the picture over.
    let on_black = [255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 0];
    let on_white = [
        255, 255, 255, 0, 255, 255, 255, 0, 128, 128, 128, 0, 0, 0, 0, 0,
    ];
    let got = cover(&on_black, &on_white);
    assert_eq!(&got[0..4], &[255, 255, 255, 255]);
    assert_eq!(&got[4..8], &[0, 0, 0, 0]);
    assert_eq!(&got[8..12], &[0, 0, 0, 127]);
    assert_eq!(&got[12..16], &[255, 255, 255, 0]);
}

#[test]
fn pointer_over_the_picture_covers_blends_and_turns_over() {
    assert_eq!(over([255, 255, 255, 255], 40, 0), 255);
    assert_eq!(over([0, 0, 0, 0], 40, 0), 40);
    assert_eq!(over([0, 0, 0, 128], 200, 0), 100);
    assert_eq!(over([255, 255, 255, 0], 40, 0), 215);
}

#[test]
fn pointer_is_drawn_at_its_hot_spot_and_cut_at_the_edges() {
    let mut s = shot(vec![255; 2 * 2 * 4], 2, 2);
    s.hot_x = 1;
    s.hot_y = 1;
    let mut pic = vec![0u8; 4 * 4 * 4];
    paint(&mut pic, 4, 4, &s, 0.0, 0.0, 1.0);
    // Only the pixel at the corner is on the picture; the rest is cut off.
    let lit: Vec<usize> = (0..16).filter(|i| pic[i * 4] == 255).collect();
    assert_eq!(lit, vec![0]);
}

#[test]
fn pointer_shrinks_with_a_shrunk_window() {
    let s = shot(vec![255; 4 * 4 * 4], 4, 4);
    let mut pic = vec![0u8; 8 * 8 * 4];
    paint(&mut pic, 8, 8, &s, 2.0, 2.0, 0.5);
    let lit: Vec<usize> = (0..64).filter(|i| pic[i * 4] == 255).collect();
    assert_eq!(lit, vec![18, 19, 26, 27]);
}

#[test]
fn windows_pointers_have_a_picture() {
    for id in [IDC_ARROW, IDC_IBEAM] {
        // SAFETY: a shared system pointer, not freed.
        let handle = unsafe { LoadCursorW(None, id) }.expect("system pointer");
        let shot = shoot(handle.0 as isize).expect("picture");
        assert!(shot.width >= 16 && shot.height >= 16);
        let covered = shot
            .bgra
            .chunks_exact(4)
            .filter(|p| p != &[0, 0, 0, 0])
            .count();
        assert!(covered > 10, "{covered} pixels of the pointer show");
    }
}
