use super::*;

#[test]
fn an_editor_window_with_news_is_due_when_the_loop_looks() {
    let gpu = Gpu::new().expect("a Direct3D device");
    let (base, config) = (Image::filled(8, 8, [0; 4]), Config::default());
    let (outer, opened) = (place::centered(400.0, 300.0), (Instant::now(), false));
    let view = View::open(&gpu, base, None, &config, outer, opened).expect("window");
    win::with_inbox(view.hwnd, |ib| ib.dirty = true);
    let now = Instant::now(); // the loop notes the time first and asks after
    std::thread::sleep(Duration::from_millis(2));
    assert!(view.next_paint().is_some_and(|due| due <= now));
}

/// Draws the editor to a PNG without showing its window, for the README:
/// `SNAPR_SHOT_DIR=... SNAPR_SHOT_BASE=picture.png cargo test -p snaprkaps-editor -- --ignored
/// editor_picture`. The drawings fit a picture of 1200 x 700.
#[test]
#[ignore = "writes a picture to SNAPR_SHOT_DIR"]
fn editor_picture() {
    use snaprkaps_annotate::{Pt, Shape, Style};
    let var = std::env::var;
    let (Ok(dir), Ok(base)) = (var("SNAPR_SHOT_DIR"), var("SNAPR_SHOT_BASE")) else {
        return;
    };
    let png = std::fs::read(base).expect("the picture");
    let (w, h, mut pixels) = snaprkaps_annotate::png::decode_rgba(&png).expect("a PNG");
    pixels.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
    let base = Image::from_bgra(w, h, pixels).expect("sized to match");

    let gpu = Gpu::new().expect("a Direct3D device");
    let (outer, opened) = (place::centered(400.0, 300.0), (Instant::now(), false));
    let fonts = Fonts::system().map(std::rc::Rc::new);
    let mut v = View::open(&gpu, base, fonts, &Config::default(), outer, opened).expect("window");
    let rect = |x, y, w, h| RectF::from_points(Pt::new(x, y), Pt::new(x + w, y + h));
    let (red, blue) = (ui::PALETTE[0], ui::PALETTE[4]);
    v.ed.doc.shapes = vec![
        Shape::Rect {
            rect: rect(896.0, 240.0, 136.0, 194.0),
            style: Style {
                color: red,
                width: 4.0,
            },
        },
        Shape::Arrow {
            from: Pt::new(700.0, 262.0),
            to: Pt::new(886.0, 290.0),
            style: Style {
                color: red,
                width: 4.0,
            },
        },
        Shape::Text {
            at: Pt::new(452.0, 240.0),
            text: "Our best day yet".into(),
            size: 30.0,
            color: red,
        },
        Shape::Step {
            center: Pt::new(1076.0, 47.0),
            number: 1,
            radius: 18.0,
            color: blue,
        },
        Shape::Pixelate {
            rect: rect(256.0, 514.0, 184.0, 66.0),
        },
    ];
    v.ed.revision += 1;

    let size = (1280u32, 800u32);
    let mut picture = None;
    // The first frames measure and prepare the glass.
    for i in 0..8 {
        let area = egui::vec2(size.0 as f32, size.1 as f32);
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, area)),
            time: Some(f64::from(i)),
            ..Default::default()
        };
        let ctx = v.ctx.clone();
        let out = ctx.run(raw, |ctx| ui::frame(&mut v, ctx));
        let render = crate::prefs_ui::shots::render;
        picture = Some(render(&gpu, &mut v.renderer, &ctx, out, size));
    }
    let png = snaprkaps_annotate::png::encode(&picture.expect("drawn")).expect("png");
    std::fs::write(format!("{dir}/editor.png"), png).expect("write the picture");
}
