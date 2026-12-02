//! A contact sheet of frame styles, to check the look by eye.

use super::*;

/// Writes a contact sheet of frame styles to `SNAPR_FRAME_PREVIEW` to check the look by eye:
/// `cargo test -p snaprkaps-annotate -- --ignored frame_preview`.
#[test]
#[ignore = "writes a picture to SNAPR_FRAME_PREVIEW"]
fn frame_preview() {
    let Some(path) = std::env::var_os("SNAPR_FRAME_PREVIEW") else {
        return;
    };
    // A stand-in screenshot: a light window with a few bars of "text".
    let data = (0..360 * 220)
        .flat_map(|i| {
            let (x, y) = (i % 360, i / 360);
            let text = (24..300).contains(&x) && y > 40 && (y / 14) % 2 == 0 && y < 190;
            let side = x < 60 && y > 20;
            match (text, side) {
                (_, true) => [190, 150, 110, 255],
                (true, _) => [150, 150, 150, 255],
                _ => [236, 240, 241, 255],
            }
        })
        .collect();
    let picture = Image::from_bgra(360, 220, data).expect("sample");
    let base = FrameSettings {
        enabled: true,
        ..FrameSettings::default()
    };
    let styles = [
        base.clone(),
        FrameSettings {
            background: FrameBg::Blur,
            window_bar: true,
            ..base.clone()
        },
        FrameSettings {
            background: FrameBg::Gradient("copper_dusk".into()),
            aspect: FrameAspect::Ratio16x9,
            ..base.clone()
        },
        FrameSettings {
            background: FrameBg::Solid([122, 167, 255, 255]),
            aspect: FrameAspect::Ratio1x1,
            window_bar: true,
            ..base
        },
    ];
    let shots: Vec<Image> = styles.iter().map(|s| render(&picture, s, None)).collect();
    let width = shots.iter().map(|s| s.width).max().unwrap_or(1);
    let height = shots.iter().map(|s| s.height + 12).sum();
    let mut sheet = Image::filled(width, height, [255, 255, 255, 255]);
    let mut top = 0;
    for shot in &shots {
        let row = shot.width as usize * 4;
        for y in 0..shot.height {
            let to = (top + y) as usize * width as usize * 4;
            let from = y as usize * row;
            sheet.data[to..to + row].copy_from_slice(&shot.data[from..from + row]);
        }
        top += shot.height + 12;
    }
    let png = crate::png::encode(&sheet).expect("encode");
    std::fs::write(path, png).expect("write preview");
}
