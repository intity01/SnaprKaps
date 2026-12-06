//! Output sizes and pixel values for every frame option, without a window.

use std::path::PathBuf;

use super::*;

const RED: [u8; 4] = [0, 0, 200, 255];
const SOLID: [u8; 4] = [10, 120, 90, 255];

/// A plain style: solid background, no corners, no shadow.
fn plain() -> FrameSettings {
    FrameSettings {
        enabled: true,
        background: FrameBg::Solid(SOLID),
        wallpaper_blur: 0,
        padding: 20,
        corner_radius: 0,
        shadow: 0.0,
        aspect: FrameAspect::Auto,
        window_bar: false,
    }
}

/// `SOLID` is RGBA; images are BGRA.
const SOLID_BGRA: [u8; 4] = [90, 120, 10, 255];

fn near(a: [u8; 4], b: [u8; 3], tolerance: u8) -> bool {
    (0..3).all(|c| a[c].abs_diff(b[c]) <= tolerance)
}

#[test]
fn padding_surrounds_the_untouched_picture() {
    let picture = Image::filled(100, 60, RED);
    let out = render(&picture, &plain(), None);
    assert_eq!((out.width, out.height), (140, 100));
    assert_eq!(out.pixel(0, 0), SOLID_BGRA);
    assert_eq!(out.pixel(19, 50), SOLID_BGRA);
    assert_eq!(out.pixel(20, 20), RED);
    assert_eq!(out.pixel(119, 79), RED);
    assert_eq!(out.pixel(120, 80), SOLID_BGRA);
}

#[test]
fn aspect_ratios_only_add_background() {
    let size = |aspect, w, h| {
        let l = layout(w, h, &FrameSettings { aspect, ..plain() });
        assert_eq!((l.card_width, l.card_height), (w, h), "never cut or scaled");
        assert!(l.width >= w + 40 && l.height >= h + 40);
        (l.width, l.height)
    };
    assert_eq!(size(FrameAspect::Auto, 100, 60), (140, 100));
    assert_eq!(size(FrameAspect::Ratio16x9, 100, 60), (178, 100));
    assert_eq!(size(FrameAspect::Ratio1x1, 100, 60), (140, 140));
    assert_eq!(size(FrameAspect::Ratio4x3, 100, 60), (140, 105));
    assert_eq!(size(FrameAspect::Ratio16x9, 600, 20), (640, 360));
    assert_eq!(size(FrameAspect::Ratio1x1, 20, 600), (640, 640));
}

#[test]
fn rounded_corners_show_the_background_and_straight_edges_do_not() {
    let picture = Image::filled(100, 60, RED);
    let style = FrameSettings {
        corner_radius: 12,
        ..plain()
    };
    let out = render(&picture, &style, None);
    for (x, y) in [(20, 20), (119, 20), (20, 79), (119, 79)] {
        assert_eq!(out.pixel(x, y), SOLID_BGRA, "corner {x},{y}");
    }
    assert_eq!(out.pixel(70, 20), RED);
    assert_eq!(out.pixel(20, 50), RED);
    assert_eq!(out.pixel(32, 32), RED);
    // Radius larger than the picture is limited instead of failing.
    let huge = FrameSettings {
        corner_radius: 64,
        ..plain()
    };
    assert_eq!(render(&Image::filled(8, 4, RED), &huge, None).width, 48);
}

#[test]
fn shadow_darkens_mostly_below_the_card_and_never_the_picture() {
    let picture = Image::filled(100, 60, RED);
    let style = FrameSettings {
        padding: 64,
        shadow: 0.55,
        ..plain()
    };
    let out = render(&picture, &style, None);
    let (below, above, far) = (out.pixel(114, 130), out.pixel(114, 58), out.pixel(0, 0));
    assert!(
        below[1] < above[1] && above[1] < SOLID_BGRA[1],
        "{below:?} {above:?}"
    );
    assert_eq!(far, SOLID_BGRA);
    assert_eq!(out.pixel(64, 64), RED);
    assert_eq!(out.pixel(163, 123), RED);
}

#[test]
fn window_bar_adds_a_strip_with_three_dots_above_the_picture() {
    let picture = Image::filled(100, 60, RED);
    let style = FrameSettings {
        window_bar: true,
        ..plain()
    };
    let out = render(&picture, &style, None);
    assert_eq!((out.width, out.height), (140, 128));
    let dots: Vec<[u8; 4]> = [16, 36, 56].iter().map(|x| out.pixel(20 + x, 34)).collect();
    assert_eq!(dots[0], [0x57, 0x5F, 0xFF, 255]);
    assert_eq!(dots[1], [0x2E, 0xBC, 0xFE, 255]);
    assert_eq!(dots[2], [0x40, 0xC8, 0x28, 255]);
    assert_eq!(out.pixel(110, 34), [0x30, 0x2B, 0x2B, 255]);
    assert_eq!(out.pixel(20, 48), RED);
    // A picture narrower than the dots still renders.
    assert_eq!(render(&Image::filled(10, 10, RED), &style, None).width, 50);
}

#[test]
fn every_gradient_runs_from_its_first_colour_to_its_second() {
    let picture = Image::filled(100, 60, RED);
    for (id, _, _) in GRADIENT_PRESETS {
        let style = FrameSettings {
            background: FrameBg::Gradient((*id).into()),
            ..plain()
        };
        let out = render(&picture, &style, None);
        let (a, b) = background::endpoints(id);
        let bgr = |c: [u8; 3]| [c[2], c[1], c[0]];
        assert!(near(out.pixel(0, 0), bgr(a), 1), "{id}");
        assert!(near(out.pixel(139, 99), bgr(b), 1), "{id}");
    }
    assert!((6..=8).contains(&GRADIENT_PRESETS.len()));
}

#[test]
fn blurred_background_comes_from_the_picture_and_is_dimmed() {
    let picture = Image::filled(320, 200, [200, 100, 40, 255]);
    let style = FrameSettings {
        background: FrameBg::Blur,
        ..plain()
    };
    let out = render(&picture, &style, None);
    assert!(
        near(out.pixel(0, 0), [117, 58, 23], 1),
        "{:?}",
        out.pixel(0, 0)
    );
    assert_eq!(out.pixel(180, 120), [200, 100, 40, 255]);
    // Smaller than one blur block.
    assert_eq!(render(&Image::filled(3, 2, RED), &style, None).width, 43);
}

#[test]
fn users_image_fills_the_area_without_stretching() {
    // Left half blue, right half green, 200 x 50: on a square canvas the sides are cut.
    let data = (0..200 * 50)
        .flat_map(|i| {
            if i % 200 < 100 {
                [255, 0, 0, 255]
            } else {
                [0, 255, 0, 255]
            }
        })
        .collect();
    let wallpaper = Image::from_bgra(200, 50, data).expect("wallpaper");
    let style = FrameSettings {
        background: FrameBg::Image(PathBuf::from(r"C:\w.png")),
        ..plain()
    };
    let out = render(&Image::filled(60, 60, RED), &style, Some(&wallpaper));
    assert_eq!((out.width, out.height), (100, 100));
    assert_eq!(out.pixel(2, 2), [255, 0, 0, 255]);
    assert_eq!(out.pixel(97, 97), [0, 255, 0, 255]);
}

#[test]
fn missing_image_falls_back_to_the_default_gradient_and_warns_once() {
    let picture = Image::filled(40, 30, RED);
    let missing = std::env::temp_dir().join("snaprkaps-no-such-wallpaper.png");
    let style = FrameSettings {
        background: FrameBg::Image(missing),
        ..plain()
    };
    let fallback = FrameSettings {
        background: FrameBg::Gradient(DEFAULT_GRADIENT.into()),
        ..plain()
    };
    let mut framer = Framer::default();
    let (first, warning) = framer.apply(&picture, &style);
    assert!(warning.expect("first time").contains("default gradient"));
    assert_eq!(first, render(&picture, &fallback, None));
    assert_eq!(framer.apply(&picture, &style).1, None);
}

#[test]
fn a_real_image_file_is_loaded_and_used() {
    let path = std::env::temp_dir().join(format!("snaprkaps-wallpaper-{}.png", std::process::id()));
    let png = crate::png::encode(&Image::filled(16, 16, [5, 6, 7, 255])).expect("encode");
    std::fs::write(&path, png).expect("write");
    let style = FrameSettings {
        background: FrameBg::Image(path.clone()),
        ..plain()
    };
    let (out, warning) = Framer::default().apply(&Image::filled(20, 20, RED), &style);
    let _ = std::fs::remove_file(path);
    assert_eq!(warning, None);
    assert_eq!(out.pixel(1, 1), [5, 6, 7, 255]);
}

#[test]
fn see_through_solid_colour_is_laid_over_the_default_dark() {
    let style = FrameSettings {
        background: FrameBg::Solid([255, 255, 255, 128]),
        ..plain()
    };
    let px = render(&Image::filled(10, 10, RED), &style, None).pixel(0, 0);
    assert_eq!(px[3], 255);
    assert!(px[0] > 128 && px[0] < 180, "{px:?}");
}

/// Release timing for the `R11` budget; run with
/// `cargo test --release -p snaprkaps-annotate -- --ignored --nocapture frame_time`.
#[test]
#[ignore = "timing, only meaningful in a release build"]
fn frame_time() {
    let picture = Image::filled(1920, 1080, [90, 60, 30, 255]);
    for background in [FrameBg::default(), FrameBg::Blur] {
        let style = FrameSettings {
            background: background.clone(),
            ..FrameSettings::default()
        };
        let mut times: Vec<f64> = (0..21)
            .map(|_| {
                let t = std::time::Instant::now();
                std::hint::black_box(render(&picture, &style, None));
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!("{background:?}: median {:.2} ms", times[10]);
    }
}
