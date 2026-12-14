//! Deterministic GIF bench for SNAPR-015, run by `tasks/measure_gif.py`.
//! Encodes a fixed screen-like sequence (wallpaper, a window with text lines, a photo-like gradient,
//! a moving cursor, text being typed, a short pause) and writes the source frames next to the GIF
//! so quality can be compared with ffmpeg. Ignored by default; needs `SNAPR_BENCH_DIR`.

use snaprkaps_record::gif::GifEncoder;

const W: u32 = 1920;
const H: u32 = 1080;
const FPS: u32 = 15;
const FRAMES: u32 = 75;

fn put(buf: &mut [u8], x: u32, y: u32, rgb: [u8; 3]) {
    if x < W && y < H {
        let i = ((y * W + x) * 4) as usize;
        buf[i] = rgb[2];
        buf[i + 1] = rgb[1];
        buf[i + 2] = rgb[0];
        buf[i + 3] = 255;
    }
}

fn rect(buf: &mut [u8], x0: u32, y0: u32, w: u32, h: u32, rgb: [u8; 3]) {
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            put(buf, x, y, rgb);
        }
    }
}

/// Small deterministic hash for photo-like noise.
fn noise(x: u32, y: u32) -> u32 {
    let mut v = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263);
    v = (v ^ (v >> 13)).wrapping_mul(1_274_126_177);
    (v ^ (v >> 16)) & 15
}

fn frame(n: u32) -> Vec<u8> {
    let mut buf = vec![0u8; (W * H * 4) as usize];
    for y in 0..H {
        for x in 0..W {
            // Wallpaper: a soft two-colour gradient.
            let t = (x + y) * 255 / (W + H);
            put(
                &mut buf,
                x,
                y,
                [40 + (t / 3) as u8, 70 + (t / 4) as u8, 120 + (t / 3) as u8],
            );
        }
    }
    // A window with a title bar and lines of "text".
    rect(&mut buf, 120, 80, 760, 520, [250, 250, 250]);
    rect(&mut buf, 120, 80, 760, 36, [230, 232, 236]);
    for line in 0..14u32 {
        let len = 200 + (line * 97 % 420);
        rect(&mut buf, 150, 140 + line * 30, len, 10, [60, 64, 72]);
    }
    // Text being typed on the last line: grows 8 px per frame until frame 50, then pauses.
    rect(
        &mut buf,
        150,
        140 + 14 * 30,
        8 * n.min(50),
        10,
        [20, 90, 200],
    );
    // A photo-like area: smooth colour with fine noise (worst case for a 256-colour palette).
    for y in 120..560 {
        for x in 920..1220 {
            let k = noise(x, y) as u8;
            let r = (x - 920) * 200 / 300;
            let g = (y - 120) * 200 / 440;
            put(
                &mut buf,
                x,
                y,
                [30 + r as u8 + k, 60 + g as u8 + k, 140 - (g / 2) as u8 + k],
            );
        }
    }
    // The cursor moves across the window, then rests (frames 60..75 are the same picture).
    let p = n.min(60);
    let (cx, cy) = (200 + p * 9, 200 + p * 4);
    rect(&mut buf, cx, cy, 14, 20, [0, 0, 0]);
    rect(&mut buf, cx + 2, cy + 2, 10, 16, [255, 255, 255]);
    buf
}

#[test]
#[ignore = "writes files; run through tasks/measure_gif.py"]
fn gif_bench_encodes_screen_like_sequence() {
    let dir = std::path::PathBuf::from(std::env::var("SNAPR_BENCH_DIR").expect("SNAPR_BENCH_DIR"));
    std::fs::create_dir_all(&dir).expect("bench dir");
    let gif = dir.join("bench.gif");
    let mut raw = Vec::with_capacity((W * H * 4 * FRAMES) as usize);
    let mut enc = GifEncoder::create(&gif, W, H, FPS).expect("create gif");
    let t0 = std::time::Instant::now();
    for n in 0..FRAMES {
        let f = frame(n);
        enc.write_bgra(&f, W, H).expect("write frame");
        raw.extend_from_slice(&f);
    }
    enc.finish().expect("finish gif");
    let encode_ms = t0.elapsed().as_millis();
    std::fs::write(dir.join("source.bgra"), &raw).expect("source frames");
    println!(
        "GIFBENCH {{\"gif\": {:?}, \"source\": {:?}, \"w\": {W}, \"h\": {H}, \"fps\": {FPS}, \"frames\": {FRAMES}, \"encode_ms\": {encode_ms}}}",
        gif.display().to_string(),
        dir.join("source.bgra").display().to_string()
    );
}
