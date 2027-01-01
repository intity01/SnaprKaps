//! A picture cut to a shape in a frame.

use snaprkaps_core::Cut;

use super::*;
use crate::mask;

#[test]
fn the_blurred_background_of_a_circle_has_no_dark_corners() {
    let whole = Image::filled(320, 320, [40, 90, 200, 255]);
    let mut circle = whole.clone();
    mask::cut_away(&mut circle, Cut::Circle);
    let style = FrameSettings {
        enabled: true,
        background: FrameBg::Blur,
        shadow: 0.0,
        window_bar: false,
        ..FrameSettings::default()
    };
    let (expected, got) = (render(&whole, &style, None), render(&circle, &style, None));
    for c in 0..3 {
        let (e, g) = (expected.pixel(2, 2)[c], got.pixel(2, 2)[c]);
        assert!(e.abs_diff(g) <= 2, "channel {c}: {g}, not {e}");
    }
}
