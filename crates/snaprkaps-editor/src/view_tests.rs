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

    let png = snaprkaps_annotate::png::encode(&drawn(&gpu, &mut v)).expect("png");
    std::fs::write(format!("{dir}/editor.png"), png).expect("write the picture");
}

/// The window as the user sees it, a few frames in.
fn drawn(gpu: &Gpu, v: &mut View) -> Image {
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
        let out = ctx.run(raw, |ctx| ui::frame(v, ctx));
        let render = crate::prefs_ui::shots::render;
        picture = Some(render(gpu, &mut v.renderer, &ctx, out, size));
    }
    picture.expect("drawn")
}

/// The crop tool with each shape, the spotlight and a turned picture:
/// `SNAPR_SHOT_DIR=... cargo test -p snaprkaps-editor -- --ignored editor_shapes`.
#[test]
#[ignore = "writes pictures to SNAPR_SHOT_DIR"]
fn editor_shapes() {
    use snaprkaps_annotate::{Cut, Pt, Tool};
    let Ok(dir) = std::env::var("SNAPR_SHOT_DIR") else {
        return;
    };
    let (w, h) = (1200u32, 700u32);
    let pixels = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .flat_map(|(x, y)| match (x / 70 + y / 50) % 3 {
            0 => [120, 200, 250, 255],
            1 => [160, 90, 40, 255],
            _ => [240, 235, 230, 255],
        })
        .collect();
    let base = Image::from_bgra(w, h, pixels).expect("sized to match");
    let gpu = Gpu::new().expect("a Direct3D device");
    let fonts = Fonts::system().map(std::rc::Rc::new);
    for (name, cut, spotlight, turned, tool) in [
        ("rounded", Cut::Rounded, false, false, Tool::Crop),
        ("ellipse", Cut::Ellipse, false, false, Tool::Crop),
        ("circle-done", Cut::Circle, false, false, Tool::Arrow),
        ("spotlight", Cut::Ellipse, true, false, Tool::Crop),
        ("turned", Cut::Ellipse, false, true, Tool::Crop),
    ] {
        let (outer, opened) = (place::centered(400.0, 300.0), (Instant::now(), false));
        let (base, fonts) = (base.clone(), fonts.clone());
        let mut v =
            View::open(&gpu, base, fonts, &Config::default(), outer, opened).expect("window");
        v.ed.tool = tool;
        v.ed.doc.crop = Some(RectF::from_points(
            Pt::new(300.0, 120.0),
            Pt::new(if cut == Cut::Circle { 760.0 } else { 1000.0 }, 580.0),
        ));
        v.ed.doc.mask.cut = cut;
        v.ed.doc.mask.spotlight = spotlight;
        v.ed.revision += 1;
        if turned {
            v.ed.turn(true);
        }
        let png = snaprkaps_annotate::png::encode(&drawn(&gpu, &mut v)).expect("png");
        std::fs::write(format!("{dir}/crop-{name}.png"), png).expect("write the picture");
        let out = snaprkaps_annotate::png::encode(&v.exported()).expect("png");
        std::fs::write(format!("{dir}/out-{name}.png"), out).expect("write the result");
    }
}
