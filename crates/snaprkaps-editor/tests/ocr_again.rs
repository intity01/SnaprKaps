//! Copy text must not crash the app when the press before it ended early, on a picture too large
//! for Windows or on a PC without an OCR language. In a file of its own, so that no other test
//! keeps the Windows runtime loaded in between.
#![cfg(windows)]

#[test]
fn ocr_can_be_used_again_after_it_refused_a_picture() {
    let wide = vec![255u8; 100_000 * 4];
    for _ in 0..2 {
        let refused = snaprkaps_editor::recognize_bgra(100_000, 1, &wide);
        assert!(refused.is_err_and(|e| e.contains("too large")));
    }
    // Without an OCR language this is an error, which is fine here.
    let _ = snaprkaps_editor::recognize_bgra(100, 100, &wide);
}
