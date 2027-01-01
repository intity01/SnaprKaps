//! How long the editor works on each frame while a person uses it, without a window on the
//! screen or the mouse: `cargo test -p snaprkaps-editor -- --ignored --nocapture editor_pace`.

use super::*;
use snaprkaps_annotate::{Cut, Pt, Tool};

fn frame(v: &mut View, n: &mut u32) -> f64 {
    let area = egui::vec2(1600.0, 900.0);
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, area)),
        time: Some(f64::from(*n) / 60.0),
        ..Default::default()
    };
    *n += 1;
    let ctx = v.ctx.clone();
    let t = Instant::now();
    let _ = ctx.run(raw, |ctx| ui::frame(v, ctx));
    ms(t.elapsed())
}

#[test]
#[ignore = "prints timings; run it on a build like the released one"]
fn editor_pace() {
    let gpu = Gpu::new().expect("a Direct3D device");
    let fonts = Fonts::system().map(std::rc::Rc::new);
    for (w, h) in [(788u32, 788u32), (1920, 1080)] {
        let pixels = (0..w * h)
            .flat_map(|i| {
                [
                    (i % 251) as u8,
                    (i / w % 241) as u8,
                    (i % 13 * 19) as u8,
                    255,
                ]
            })
            .collect();
        let base = Image::from_bgra(w, h, pixels).expect("sized to match");
        for cut in [Cut::Rect, Cut::Circle] {
            let (outer, opened) = (place::centered(400.0, 300.0), (Instant::now(), false));
            let config = Config::default();
            let (base, fonts) = (base.clone(), fonts.clone());
            let mut v = View::open(&gpu, base, fonts, &config, outer, opened).expect("window");
            v.ed.tool = Tool::Crop;
            v.ed.doc.mask.cut = cut;
            v.ed.revision += 1;
            let n = &mut 0;
            let mut said = format!("{w}x{h} {cut:?}:");
            let mut say = |what: &str, times: &[f64]| {
                let worst = times.iter().copied().fold(0.0, f64::max);
                let middle = times.iter().sum::<f64>() / times.len() as f64;
                said += &format!(" {what} {middle:.0}/{worst:.0};");
            };
            say("open", &[frame(&mut v, n)]);
            for _ in 0..8 {
                frame(&mut v, n);
            }
            say("still", &[0; 5].map(|_| frame(&mut v, n)));
            let at = |i: u32| Pt::new(100.0 + 30.0 * i as f32, 100.0 + 30.0 * i as f32);
            v.ed.press(at(0), false);
            let drag = [2, 4, 6, 8, 10, 12].map(|i| {
                v.ed.drag_to(at(i));
                frame(&mut v, n)
            });
            say("crop drag", &drag);
            v.ed.release(at(12));
            say("let go", &[frame(&mut v, n)]);
            v.ed.press(at(12), false);
            let drag = [13, 14, 15, 16, 17, 18].map(|i| {
                v.ed.drag_to(at(i));
                frame(&mut v, n)
            });
            say("corner drag", &drag);
            v.ed.release(at(18));
            v.ed.set_spotlight(true);
            say("spotlight", &[frame(&mut v, n)]);
            v.ed.set_spotlight(false);
            v.ed.turn(true);
            say("turn", &[frame(&mut v, n)]);
            let t = Instant::now();
            let picture = v.exported();
            say("export", &[ms(t.elapsed())]);
            let t = Instant::now();
            snaprkaps_annotate::png::encode(&picture).expect("png");
            say("png", &[ms(t.elapsed())]);
            println!("{said}");
        }
    }
}
