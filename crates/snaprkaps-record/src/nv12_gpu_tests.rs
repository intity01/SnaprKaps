use super::*;
use crate::nv12::bgra_to_nv12;

/// A screen-like picture: flat areas, thin coloured lines, a gradient and noise.
fn sample(w: u32, h: u32) -> Vec<u8> {
    let mut seed = 7u32;
    (0..w * h)
        .flat_map(|i| {
            let (x, y) = (i % w, i / w);
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            match (x * 4 / w, y * 2 / h) {
                (0, _) => [40, 30, 30, 255],
                (1, _) if x % 7 == 0 => [0, 60, 250, 255],
                (1, _) => [250, 250, 250, 255],
                (2, _) => [(x * 255 / w) as u8, (y * 255 / h) as u8, 128, 255],
                (_, 0) => [seed as u8, (seed >> 8) as u8, (seed >> 16) as u8, 255],
                _ => [200, 90, 20, 255],
            }
        })
        .collect()
}

fn upload(gpu: &Gpu, bgra: &[u8], w: u32, h: u32) -> ID3D11Texture2D {
    let seen = Some(D3D11_BIND_SHADER_RESOURCE);
    let t = texture(gpu, (w, h), DXGI_FORMAT_B8G8R8A8_UNORM, seen).expect("texture");
    // SAFETY: `bgra` holds `h` rows of `w * 4` bytes.
    unsafe {
        gpu.context
            .UpdateSubresource(&t, 0, None, bgra.as_ptr().cast(), w * 4, 0);
    }
    t
}

#[test]
fn the_card_makes_the_same_bytes_as_the_processor() {
    let gpu = Gpu::new().expect("gpu");
    // HD and small pictures have different colours; 1002 is not a round number of bytes a row.
    for (w, h) in [(1920, 1080), (1002, 602), (640, 360), (16, 16)] {
        let bgra = sample(w, h);
        let card = Nv12Gpu::new(&gpu, w, h).expect("converter");
        card.keep(&upload(&gpu, &bgra, w, h), 0, 0);
        let (mut here, mut there) = (Vec::new(), Vec::new());
        bgra_to_nv12(&bgra, w, h, &mut here);
        for _ in 0..2 {
            card.convert(&mut there).expect("convert");
            assert!(here == there, "{w}x{h}");
        }
    }
}

#[test]
fn the_card_keeps_only_the_chosen_part() {
    let gpu = Gpu::new().expect("gpu");
    let (w, h, left, top) = (320usize, 200usize, 34usize, 51usize);
    let bgra = sample(w as u32, h as u32);
    let part: Vec<u8> = (top..top + 100)
        .flat_map(|y| &bgra[(y * w + left) * 4..][..120 * 4])
        .copied()
        .collect();
    let card = Nv12Gpu::new(&gpu, 120, 100).expect("converter");
    card.keep(
        &upload(&gpu, &bgra, w as u32, h as u32),
        left as u32,
        top as u32,
    );
    let (mut here, mut there) = (Vec::new(), Vec::new());
    bgra_to_nv12(&part, 120, 100, &mut here);
    card.convert(&mut there).expect("convert");
    assert!(here == there);
}
