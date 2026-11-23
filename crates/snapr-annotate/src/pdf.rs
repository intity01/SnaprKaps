//! A one-page PDF holding the image losslessly (8-bit RGB, Flate), the page the size of the
//! image at 96 DPI.

use crate::formats::rgb;
use crate::image::Image;

/// Page size in PDF points for `px` pixels at 96 DPI.
fn points(px: u32) -> String {
    let pt = px as f64 * 72.0 / 96.0;
    let s = format!("{pt:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn encode(img: &Image) -> Vec<u8> {
    let pixels = miniz_oxide::deflate::compress_to_vec_zlib(&rgb(img), 6);
    let (w, h) = (points(img.width), points(img.height));
    let content = format!("q {w} 0 0 {h} 0 0 cm /Im0 Do Q\n");
    let mut out: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    let mut object = |out: &mut Vec<u8>, head: String, stream: Option<&[u8]>| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n{head}\n", offsets.len()).as_bytes());
        if let Some(s) = stream {
            out.extend_from_slice(b"stream\n");
            out.extend_from_slice(s);
            out.extend_from_slice(b"\nendstream\n");
        }
        out.extend_from_slice(b"endobj\n");
    };
    object(&mut out, "<< /Type /Catalog /Pages 2 0 R >>".into(), None);
    object(
        &mut out,
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        None,
    );
    object(
        &mut out,
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] \
             /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>"
        ),
        None,
    );
    object(
        &mut out,
        format!(
            "<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB \
             /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>",
            img.width,
            img.height,
            pixels.len()
        ),
        Some(&pixels),
    );
    object(
        &mut out,
        format!("<< /Length {} >>", content.len()),
        Some(content.as_bytes()),
    );
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes(),
    );
    for o in &offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            offsets.len() + 1
        )
        .as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(hay: &[u8], needle: &[u8]) -> usize {
        hay.windows(needle.len())
            .position(|w| w == needle)
            .expect("present")
    }

    #[test]
    fn the_page_is_the_image_size_at_96_dpi() {
        assert_eq!(points(96), "72");
        assert_eq!(points(1920), "1440");
        assert_eq!(points(1), "0.75");
        let pdf = encode(&Image::filled(1920, 2, [1, 2, 3, 255]));
        assert!(pdf.starts_with(b"%PDF-1.4\n"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        find(&pdf, b"/MediaBox [0 0 1440 1.5]");
    }

    #[test]
    fn the_cross_reference_table_points_at_every_object() {
        let pdf = encode(&Image::filled(3, 3, [9, 9, 9, 255]));
        let start: usize = {
            let s = find(&pdf, b"startxref\n") + 10;
            let end = s + pdf[s..].iter().position(|b| *b == b'\n').unwrap();
            std::str::from_utf8(&pdf[s..end]).unwrap().parse().unwrap()
        };
        assert!(pdf[start..].starts_with(b"xref\n0 6\n"));
        let table = std::str::from_utf8(&pdf[start..]).unwrap();
        for (n, line) in table.lines().skip(3).take(5).enumerate() {
            let off: usize = line[..10].parse().unwrap();
            let head = format!("{} 0 obj", n + 1);
            assert!(pdf[off..].starts_with(head.as_bytes()), "object {}", n + 1);
        }
    }

    #[test]
    fn the_image_stream_holds_the_exact_pixels() {
        let mut img = Image::filled(5, 4, [10, 20, 30, 255]);
        img.data[0..4].copy_from_slice(&[200, 100, 50, 255]);
        let pdf = encode(&img);
        let s = find(&pdf, b"stream\n") + 7;
        let e = s + find(&pdf[s..], b"\nendstream");
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&pdf[s..e]).unwrap();
        assert_eq!(raw, rgb(&img));
        assert_eq!(&raw[..3], &[50, 100, 200]);
    }
}
