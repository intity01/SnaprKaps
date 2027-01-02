//! PNG encoding for export (Ctrl+C clipboard PNG, Ctrl+S and auto-save).

use crate::image::Image;

/// Encodes `img` as an 8-bit PNG. Most screenshots are opaque and get no alpha channel: that
/// makes files smaller and encoding faster. A picture cut to a shape keeps its transparency.
pub fn encode(img: &Image) -> Result<Vec<u8>, ::png::EncodingError> {
    let (pixels, color) = if img.is_opaque() {
        (crate::formats::rgb(img), ::png::ColorType::Rgb)
    } else {
        (img.to_rgba_alpha(), ::png::ColorType::Rgba)
    };
    let mut out = Vec::new();
    {
        let mut enc = ::png::Encoder::new(&mut out, img.width, img.height);
        enc.set_color(color);
        enc.set_depth(::png::BitDepth::Eight);
        enc.set_compression(::png::Compression::Fast);
        let mut w = enc.write_header()?;
        w.write_image_data(&pixels)?;
        w.finish()?;
    }
    Ok(out)
}

/// Decodes an 8-bit (or expanded) PNG into `(width, height, unmultiplied_rgba)`.
pub fn decode_rgba(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = ::png::Decoder::new(std::io::Cursor::new(bytes));
    dec.set_transformations(::png::Transformations::EXPAND | ::png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let data = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        ::png::ColorType::Rgba => data.to_vec(),
        ::png::ColorType::Rgb => data
            .chunks_exact(3)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        ::png::ColorType::GrayscaleAlpha => data
            .chunks_exact(2)
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        ::png::ColorType::Grayscale => data.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        ::png::ColorType::Indexed => return None,
    };
    Some((info.width, info.height, rgba))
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
    fn decode_rgba_reads_about_icon() {
        let bytes = include_bytes!("../../../assets/icon/snaprkaps-about.png");
        let (w, h, rgba) = decode_rgba(bytes).expect("valid about png");
        assert_eq!((w, h), (64, 64));
        assert_eq!(rgba.len(), 64 * 64 * 4);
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
