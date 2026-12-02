//! PNG encoding for export (Ctrl+C clipboard PNG, Ctrl+S and auto-save).

use crate::image::Image;

/// Encodes `img` as an 8-bit RGB PNG. Screenshots are opaque, so the alpha channel is
/// dropped: that makes files smaller and encoding faster.
pub fn encode(img: &Image) -> Result<Vec<u8>, ::png::EncodingError> {
    let mut rgb = Vec::with_capacity(img.width as usize * img.height as usize * 3);
    for px in img.data.chunks_exact(4) {
        rgb.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    let mut out = Vec::new();
    {
        let mut enc = ::png::Encoder::new(&mut out, img.width, img.height);
        enc.set_color(::png::ColorType::Rgb);
        enc.set_depth(::png::BitDepth::Eight);
        enc.set_compression(::png::Compression::Fast);
        let mut w = enc.write_header()?;
        w.write_image_data(&rgb)?;
        w.finish()?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decode(bytes: &[u8]) -> Image {
        let dec = ::png::Decoder::new(std::io::Cursor::new(bytes));
        let mut reader = dec.read_info().unwrap();
        let (w, h) = (reader.info().width, reader.info().height);
        let mut buf = vec![0; w as usize * h as usize * 3];
        reader.next_frame(&mut buf).unwrap();
        let rgba: Vec<u8> = buf
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect();
        Image::from_rgba(w, h, rgba).unwrap()
    }

    #[test]
    fn round_trip_keeps_size_and_pixels() {
        let mut img = Image::filled(7, 3, [10, 20, 30, 255]);
        img.data[4..8].copy_from_slice(&[200, 100, 50, 255]);
        let back = decode(&encode(&img).unwrap());
        assert_eq!(back, img);
    }

    #[test]
    fn starts_with_the_png_signature() {
        let bytes = encode(&Image::filled(1, 1, [0, 0, 0, 255])).unwrap();
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
    }
}
