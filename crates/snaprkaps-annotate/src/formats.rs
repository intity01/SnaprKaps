//! The file types Save writes: PNG, JPG (quality 90), PDF (one page, lossless) and WebP
//! (lossless). All encoders are Rust; auto-save and the clipboard stay PNG.

use std::path::Path;

use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPEncoder;
use image::ExtendedColorType;

use crate::image::Image;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpg,
    Pdf,
    Webp,
}

/// JPG quality (1–100).
pub const JPG_QUALITY: u8 = 90;

impl Format {
    pub const ALL: [Format; 4] = [Format::Png, Format::Jpg, Format::Pdf, Format::Webp];

    /// The file extension, without the dot.
    pub fn ext(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpg => "jpg",
            Format::Pdf => "pdf",
            Format::Webp => "webp",
        }
    }

    /// The name shown in the save dialog's type list.
    pub fn label(self) -> &'static str {
        match self {
            Format::Png => "PNG image",
            Format::Jpg => "JPG image",
            Format::Pdf => "PDF document",
            Format::Webp => "WebP image",
        }
    }

    /// The format a path's extension names (`.jpeg` too), if any.
    pub fn from_path(p: &Path) -> Option<Format> {
        let ext = p.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "png" => Some(Format::Png),
            "jpg" | "jpeg" => Some(Format::Jpg),
            "pdf" => Some(Format::Pdf),
            "webp" => Some(Format::Webp),
            _ => None,
        }
    }
}

/// The pixels as packed RGB, without their alpha: see [`Image::on_white`] for a cut picture.
pub fn rgb(img: &Image) -> Vec<u8> {
    let mut out = Vec::with_capacity(img.width as usize * img.height as usize * 3);
    for px in img.data.chunks_exact(4) {
        out.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    out
}

pub fn encode(img: &Image, f: Format) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let opaque = img.is_opaque();
    let white;
    // JPG and PDF have no transparency: a cut picture lies on white there.
    let img = if opaque || matches!(f, Format::Png | Format::Webp) {
        img
    } else {
        white = img.on_white();
        &white
    };
    match f {
        Format::Png => return crate::png::encode(img).map_err(|e| e.to_string()),
        Format::Webp if !opaque => WebPEncoder::new_lossless(&mut out).encode(
            &img.to_rgba_alpha(),
            img.width,
            img.height,
            ExtendedColorType::Rgba8,
        ),
        Format::Pdf => return Ok(crate::pdf::encode(img)),
        Format::Jpg => JpegEncoder::new_with_quality(&mut out, JPG_QUALITY).encode(
            &rgb(img),
            img.width,
            img.height,
            ExtendedColorType::Rgb8,
        ),
        Format::Webp => WebPEncoder::new_lossless(&mut out).encode(
            &rgb(img),
            img.width,
            img.height,
            ExtendedColorType::Rgb8,
        ),
    }
    .map_err(|e| e.to_string())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test image with detail: a gradient with a few hard edges.
    pub fn sample() -> Image {
        let (w, h) = (37u32, 23u32);
        let data = (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                let edge = if x > 20 { 200 } else { 10 };
                [(x * 6) as u8, (y * 10) as u8, edge, 255]
            })
            .collect();
        Image::from_bgra(w, h, data).expect("sample")
    }

    fn decode(bytes: &[u8], f: image::ImageFormat) -> image::RgbImage {
        image::load_from_memory_with_format(bytes, f)
            .expect("decodes")
            .to_rgb8()
    }

    #[test]
    fn webp_is_lossless() {
        let img = sample();
        let back = decode(
            &encode(&img, Format::Webp).unwrap(),
            image::ImageFormat::WebP,
        );
        assert_eq!(back.dimensions(), (img.width, img.height));
        assert_eq!(back.into_raw(), rgb(&img));
    }

    #[test]
    fn jpg_reads_back_close_to_the_original() {
        let img = sample();
        let bytes = encode(&img, Format::Jpg).unwrap();
        assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF]);
        let back = decode(&bytes, image::ImageFormat::Jpeg);
        assert_eq!(back.dimensions(), (img.width, img.height));
        let diff: u64 = back
            .into_raw()
            .iter()
            .zip(rgb(&img))
            .map(|(a, b)| a.abs_diff(b) as u64)
            .sum();
        let mean = diff as f64 / (img.width * img.height * 3) as f64;
        assert!(mean < 6.0, "mean error {mean}");
    }

    #[test]
    fn png_and_pdf_have_their_headers() {
        // Their pixels are checked in png.rs and pdf.rs.
        let img = sample();
        assert!(encode(&img, Format::Png).unwrap().starts_with(b"\x89PNG"));
        assert!(encode(&img, Format::Pdf).unwrap().starts_with(b"%PDF-"));
    }

    #[test]
    fn formats_come_from_extensions() {
        for f in Format::ALL {
            let p = format!("a.{}", f.ext().to_uppercase());
            assert_eq!(Format::from_path(Path::new(&p)), Some(f));
        }
        assert_eq!(Format::from_path(Path::new("x.jpeg")), Some(Format::Jpg));
        assert_eq!(Format::from_path(Path::new("x.bmp")), None);
    }
}
