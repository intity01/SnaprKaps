//! Times what the editor does on the CPU when a pen stroke is let go: re-render the canvas
//! (`export::render`) and convert it to RGBA for the texture. No window, no input.
//!
//! `cargo run --release -p snaprkaps-annotate --example commit_time`

use std::time::Instant;

use snaprkaps_annotate::{export, Editor, Image, Pt, Tool};

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn main() {
    for (w, h) in [(768u32, 432u32), (1920, 1080), (2560, 1440)] {
        let base = Image::filled(w, h, [40, 60, 80, 255]);
        let mut ed = Editor::new(w, h);
        ed.tool = Tool::Pen;
        let mut render = Vec::new();
        let mut rgba = Vec::new();
        for s in 0..10 {
            let y = 20.0 + s as f32 * 30.0;
            let _ = ed.press(Pt::new(20.0, y), false);
            for i in 1..=60 {
                ed.drag_to(Pt::new(20.0 + i as f32 * 10.0, y + (i % 7) as f32));
            }
            ed.release(Pt::new(620.0, y));
            let t = Instant::now();
            let img = export::render(&base, &ed.doc, None);
            render.push(ms(t));
            let t = Instant::now();
            let px = img.to_rgba();
            rgba.push(ms(t));
            std::hint::black_box(px);
        }
        render.sort_by(f64::total_cmp);
        rgba.sort_by(f64::total_cmp);
        println!(
            "{w}x{h}: render median {:.2} ms max {:.2} ms; to_rgba median {:.2} ms max {:.2} ms",
            render[5], render[9], rgba[5], rgba[9]
        );
    }
}
