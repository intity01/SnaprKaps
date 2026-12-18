//! Doubles small pictures before Windows reads them: at small text sizes it drops characters,
//! such as the "1" of "1.", that it reads correctly in the same picture at twice the size.

/// The largest picture that is doubled, in pixels (about a 1080p screen).
const MAX_PIXELS: u64 = 1920 * 1200;

/// Is a picture of this size doubled? `max_side` is the longest side Windows reads.
pub fn wants_double(width: u32, height: u32, max_side: u32) -> bool {
    let fits = |side: u32| u64::from(side) * 2 <= u64::from(max_side);
    fits(width) && fits(height) && u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// The picture at twice its width and height, smoothed between neighbouring pixels.
pub fn double(bgra: &[u8], width: u32, height: u32) -> Vec<u8> {
    let (w, h) = (width as usize, height as usize);
    let stride = w * 2 * 4;
    let mut out = vec![0u8; stride * h * 2];
    // Each source row, stretched sideways into every second output row.
    for (src, dst) in bgra
        .chunks_exact(w * 4)
        .zip(out.chunks_exact_mut(stride * 2))
    {
        for x in 0..w {
            let right = (x + 1).min(w - 1);
            for c in 0..4 {
                let (a, b) = (src[x * 4 + c], src[right * 4 + c]);
                dst[x * 8 + c] = a;
                dst[x * 8 + 4 + c] = a.midpoint(b);
            }
        }
    }
    // The rows between are the average of the rows above and below.
    for y in 0..h {
        let at = y * 2 * stride;
        let below = (y + 1).min(h - 1) * 2 * stride;
        for i in 0..stride {
            out[at + stride + i] = out[at + i].midpoint(out[below + i]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ocr_double_keeps_pixels_and_smooths_between_them() {
        let px = |v: u8| [v, v, v, 255];
        let src: Vec<u8> = [0, 100, 200, 40].into_iter().flat_map(px).collect();
        let out = double(&src, 2, 2);
        let got: Vec<u8> = out.chunks_exact(4).map(|p| p[0]).collect();
        assert_eq!(
            got,
            [0, 50, 100, 100, 100, 85, 70, 70, 200, 120, 40, 40, 200, 120, 40, 40]
        );
        assert!(out.chunks_exact(4).all(|p| p[3] == 255));
    }

    #[test]
    fn ocr_doubles_only_pictures_windows_can_still_read() {
        assert!(wants_double(981, 561, 10_000));
        assert!(wants_double(1920, 1080, 10_000));
        assert!(!wants_double(3840, 2160, 10_000), "large pictures stay");
        assert!(!wants_double(1400, 300, 2600), "past the longest side");
    }
}
