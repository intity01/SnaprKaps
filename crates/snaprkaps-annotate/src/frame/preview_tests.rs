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

#[test]
fn wallpaper_default_falls_back_silently_when_unavailable_and_decodes_extensionless_file() {
    let red = [0, 0, 200, 255];
    let picture = Image::filled(40, 30, red);
    let mut framer = Framer::default();
    let style = FrameSettings {
        enabled: true,
        ..FrameSettings::default()
    };
    let missing = std::env::temp_dir().join("snaprkaps-no-TranscodedWallpaper");
    let (out, warning) = framer.apply_with_wallpaper(&picture, &style, Some(&missing));
    assert_eq!(warning, None, "system wallpaper fallback must stay silent");
    let expected = render(
        &picture,
        &FrameSettings {
            background: FrameBg::Gradient(DEFAULT_GRADIENT.into()),
            ..style
        },
        None,
    );
    assert_eq!(out, expected);

    // Extensionless TranscodedWallpaper-style file decodes via content sniffing and reloads on update.
    let path = std::env::temp_dir().join(format!("TranscodedWallpaper-{}", std::process::id()));
    let png1 = crate::png::encode(&Image::filled(16, 16, [12, 34, 56, 255])).expect("encode");
    std::fs::write(&path, png1).expect("write");
    let (out1, w1) = framer.apply_with_wallpaper(
        &picture,
        &FrameSettings {
            wallpaper_blur: 0,
            ..style.clone()
        },
        Some(&path),
    );
    assert_eq!(w1, None);
    assert_eq!(out1.pixel(1, 1), [12, 34, 56, 255]);

    let png2 = crate::png::encode(&Image::filled(24, 24, [99, 88, 77, 255])).expect("encode 2");
    std::fs::write(&path, png2).expect("overwrite");
    let (out2, _) = framer.apply_with_wallpaper(
        &picture,
        &FrameSettings {
            wallpaper_blur: 0,
            ..style
        },
        Some(&path),
    );
    let _ = std::fs::remove_file(path);
    assert_eq!(out2.pixel(1, 1), [99, 88, 77, 255]);
}

#[test]
fn wallpaper_blur_softens_sharp_image_edges() {
    let red = [0, 0, 200, 255];
    let plain = FrameSettings {
        enabled: true,
        background: FrameBg::Wallpaper,
        wallpaper_blur: 0,
        padding: 20,
        corner_radius: 0,
        shadow: 0.0,
        aspect: FrameAspect::Auto,
        window_bar: false,
    };
    let data = (0..100 * 60)
        .flat_map(|i| {
            if i % 100 < 50 {
                [240, 20, 10, 255]
            } else {
                [10, 240, 20, 255]
            }
        })
        .collect();
    let wallpaper = Image::from_bgra(100, 60, data).expect("wallpaper");
    let crisp = render(&Image::filled(20, 20, red), &plain, Some(&wallpaper));
    let blurred = render(
        &Image::filled(20, 20, red),
        &FrameSettings {
            wallpaper_blur: 6,
            ..plain
        },
        Some(&wallpaper),
    );
    let c_px = crisp.pixel(2, 2);
    let b_px = blurred.pixel(blurred.width / 2, 2);
    assert_eq!(c_px, [240, 20, 10, 255]);
    assert!(
        b_px[0] > 40 && b_px[1] > 40,
        "expected mixed seam: {b_px:?}"
    );
}
