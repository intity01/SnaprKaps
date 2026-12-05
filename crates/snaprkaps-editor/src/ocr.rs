//! Offline text recognition using Windows 11 WinRT OCR (`Windows.Media.Ocr`).
//!
//! Runs WinRT calls on a dedicated MTA worker thread so calling from the editor's STA UI
//! thread (or any test thread) never hits cross-thread STA wait restrictions.

use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};

struct WinRtGuard(bool);

impl WinRtGuard {
    fn init() -> Result<Self, String> {
        // SAFETY: initializing WinRT MTA for this dedicated worker thread.
        match unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
            Ok(()) => Ok(Self(true)),
            Err(e) if e.code() == RPC_E_CHANGED_MODE => Ok(Self(false)),
            Err(e) => Err(format!("WinRT init failed: {}", e.message())),
        }
    }
}

impl Drop for WinRtGuard {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: balances `RoInitialize` on this same thread.
            unsafe { RoUninitialize() };
        }
    }
}

/// Recognizes text in a top-down 32-bit BGRA image buffer using Windows offline OCR.
pub fn recognize_bgra(width: u32, height: u32, bgra: &[u8]) -> Result<String, String> {
    if width == 0 || height == 0 {
        return Err("Image dimensions must be non-zero".to_string());
    }
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| "Image dimensions overflow".to_string())?;
    if bgra.len() < expected {
        return Err(format!(
            "BGRA buffer too small: got {} bytes, expected at least {expected}",
            bgra.len()
        ));
    }
    let width_i32 = i32::try_from(width).map_err(|_| "Image width exceeds i32".to_string())?;
    let height_i32 = i32::try_from(height).map_err(|_| "Image height exceeds i32".to_string())?;
    let src = &bgra[..expected];
    let premul = to_premultiplied(src);
    let pixels = premul.as_deref().unwrap_or(src);

    std::thread::scope(|s| {
        s.spawn(|| recognize_mta(width, height, width_i32, height_i32, pixels))
            .join()
            .map_err(|_| "OCR worker thread failed".to_string())?
    })
}

fn to_premultiplied(bgra: &[u8]) -> Option<Vec<u8>> {
    let needs_conversion = bgra
        .chunks_exact(4)
        .any(|px| px[3] != 255 && !(px[0] == 0 && px[1] == 0 && px[2] == 0 && px[3] == 0));
    if !needs_conversion {
        return None;
    }
    let mut out = bgra.to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = u16::from(px[3]);
        if a != 255 {
            px[0] = ((u16::from(px[0]) * a + 127) / 255) as u8;
            px[1] = ((u16::from(px[1]) * a + 127) / 255) as u8;
            px[2] = ((u16::from(px[2]) * a + 127) / 255) as u8;
        }
    }
    Some(out)
}

fn recognize_mta(
    width: u32,
    height: u32,
    width_i32: i32,
    height_i32: i32,
    pixels: &[u8],
) -> Result<String, String> {
    let _winrt = WinRtGuard::init()?;
    let max_dim = OcrEngine::MaxImageDimension()
        .map_err(|e| format!("OCR dimension query failed: {}", e.message()))?;
    if width > max_dim || height > max_dim {
        return Err(format!(
            "Image too large for OCR ({width}x{height}, max {max_dim}px)"
        ));
    }

    let engine = create_engine()?;
    let writer =
        DataWriter::new().map_err(|e| format!("DataWriter create failed: {}", e.message()))?;
    writer
        .WriteBytes(pixels)
        .map_err(|e| format!("DataWriter write failed: {}", e.message()))?;
    let buffer = writer
        .DetachBuffer()
        .map_err(|e| format!("DataWriter detach failed: {}", e.message()))?;

    let bitmap = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &buffer,
        BitmapPixelFormat::Bgra8,
        width_i32,
        height_i32,
        BitmapAlphaMode::Premultiplied,
    )
    .map_err(|e| format!("SoftwareBitmap creation failed: {}", e.message()))?;

    let op = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("OCR recognize failed: {}", e.message()))?;
    let result = op
        .join()
        .map_err(|e| format!("OCR execution failed: {}", e.message()))?;
    let lines = result
        .Lines()
        .map_err(|e| format!("OCR lines failed: {}", e.message()))?;
    let count = lines
        .Size()
        .map_err(|e| format!("OCR line count failed: {}", e.message()))?;

    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        let line = lines
            .GetAt(i)
            .map_err(|e| format!("OCR line read failed: {}", e.message()))?;
        let text = line
            .Text()
            .map_err(|e| format!("OCR text read failed: {}", e.message()))?;
        out.push(text.to_string_lossy());
    }
    Ok(out.join("\n").trim().to_string())
}

fn create_engine() -> Result<OcrEngine, String> {
    if let Ok(engine) = OcrEngine::TryCreateFromUserProfileLanguages() {
        return Ok(engine);
    }
    let langs = OcrEngine::AvailableRecognizerLanguages()
        .map_err(|e| format!("Failed to query OCR languages: {}", e.message()))?;
    let count = langs
        .Size()
        .map_err(|e| format!("Failed to count OCR languages: {}", e.message()))?;
    for i in 0..count {
        if let Ok(lang) = langs.GetAt(i) {
            if let Ok(engine) = OcrEngine::TryCreateFromLanguage(&lang) {
                return Ok(engine);
            }
        }
    }
    Err("No offline Windows OCR language pack available".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use snaprkaps_annotate::shape::Pt;
    use snaprkaps_annotate::{export, Doc, Fonts, Image, Rgba, Shape};

    fn has_any_ocr_language() -> bool {
        let _winrt = WinRtGuard::init();
        OcrEngine::AvailableRecognizerLanguages()
            .and_then(|l| l.Size())
            .is_ok_and(|n| n > 0)
    }

    fn has_latin_ocr_language() -> bool {
        let _winrt = WinRtGuard::init();
        let Ok(langs) = OcrEngine::AvailableRecognizerLanguages() else {
            return false;
        };
        let Ok(n) = langs.Size() else {
            return false;
        };
        for i in 0..n {
            if let Ok(lang) = langs.GetAt(i) {
                if let Ok(tag) = lang.LanguageTag() {
                    let s = tag.to_string_lossy().to_ascii_lowercase();
                    if s.starts_with("en") || s.starts_with("fr") || s.starts_with("de") {
                        return true;
                    }
                }
            }
        }
        false
    }

    #[test]
    fn invalid_inputs_return_clear_errors() {
        assert!(recognize_bgra(0, 64, &[]).is_err());
        assert!(recognize_bgra(64, 0, &[]).is_err());
        assert!(recognize_bgra(4, 4, &[0u8; 63]).is_err());
    }

    #[test]
    fn blank_buffer_returns_empty_or_no_pack_error() {
        let blank = vec![255u8; 64 * 64 * 4];
        let res = recognize_bgra(64, 64, &blank);
        if has_any_ocr_language() {
            assert_eq!(res, Ok(String::new()));
        } else {
            assert!(res.is_err());
        }
    }

    #[test]
    fn recognizes_rendered_hello_2026() {
        let Some(fonts) = Fonts::system() else {
            return;
        };
        let base = Image::filled(320, 80, [255, 255, 255, 255]);
        let mut doc = Doc::new(320, 80);
        doc.shapes.push(Shape::Text {
            at: Pt::new(20.0, 16.0),
            text: "HELLO 2026".to_string(),
            size: 40.0,
            color: Rgba(0, 0, 0, 255),
        });
        let img = export::export(&base, &doc, Some(&fonts));
        let res = recognize_bgra(img.width, img.height, &img.data);
        if !has_any_ocr_language() {
            assert!(res.is_err());
            return;
        }
        let text = res.expect("OCR should succeed when a recognizer language is installed");
        if has_latin_ocr_language() {
            let upper = text.to_ascii_uppercase();
            assert!(
                upper.contains("HELLO") && upper.contains("2026"),
                "unexpected OCR text: {text:?}"
            );
        }
    }

    #[test]
    fn premultiplies_straight_alpha_only_when_needed() {
        assert!(to_premultiplied(&[10, 20, 30, 255, 0, 0, 0, 0]).is_none());
        let premul = to_premultiplied(&[200, 100, 50, 128]).expect("non-opaque alpha converts");
        assert_eq!(premul, vec![100, 50, 25, 128]);
    }

    #[test]
    fn works_when_called_from_sta_thread() {
        use windows::Win32::System::Com::{
            CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
        };
        // SAFETY: testing STA caller thread compatibility with scoped MTA worker.
        let init = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let blank = vec![255u8; 64 * 64 * 4];
        let res = recognize_bgra(64, 64, &blank);
        if init {
            // SAFETY: balances CoInitializeEx on this thread.
            unsafe { CoUninitialize() };
        }
        if has_any_ocr_language() {
            assert_eq!(res, Ok(String::new()));
        } else {
            assert!(res.is_err());
        }
    }
}
