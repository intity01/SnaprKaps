//! Offline text recognition using Windows 11 WinRT OCR (`Windows.Media.Ocr`).
//!
//! Reads every word with its box and hands them to `snaprkaps_core::layout_ocr`, which rebuilds
//! paragraphs, columns and list items. Runs WinRT calls on a dedicated MTA worker thread so
//! calling from the editor's STA UI thread (or any test thread) never hits cross-thread STA wait
//! restrictions.

use std::sync::OnceLock;

use crate::ocr_scale::{double, wants_double};
use snaprkaps_core::{is_spaceless_language, layout_ocr, OcrWord};
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::{OcrEngine, OcrResult};
use windows::Storage::Streams::DataWriter;
use windows::Win32::System::Com::CoIncrementMTAUsage;

/// Keeps the Windows runtime loaded from the first use until the program ends; threads without an
/// apartment of their own then run in it. Closing it after each read unloaded the OCR library
/// while the `windows` crate still held pointers into it, so a later read could crash: always
/// after listing the languages, as happens on a PC without any OCR language.
fn keep_winrt() -> Result<(), String> {
    static KEPT: OnceLock<windows::core::Result<()>> = OnceLock::new();
    // SAFETY: no arguments; the returned cookie is dropped on purpose, so the count never falls.
    let kept = KEPT.get_or_init(|| unsafe { CoIncrementMTAUsage() }.map(drop));
    kept.clone()
        .map_err(|e| format!("WinRT init failed: {}", e.message()))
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
    let src = &bgra[..expected];
    let premul = to_premultiplied(src);
    let pixels = premul.as_deref().unwrap_or(src);

    std::thread::scope(|s| {
        s.spawn(|| recognize_mta(width, height, pixels))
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

fn recognize_mta(width: u32, height: u32, pixels: &[u8]) -> Result<String, String> {
    keep_winrt()?;
    let max_dim = OcrEngine::MaxImageDimension()
        .map_err(|e| format!("OCR dimension query failed: {}", e.message()))?;
    if width > max_dim || height > max_dim {
        return Err(format!(
            "Image too large for OCR ({width}x{height}, max {max_dim}px)"
        ));
    }

    let doubled = wants_double(width, height, max_dim).then(|| double(pixels, width, height));
    let (width, height, pixels) = match &doubled {
        Some(big) => (width * 2, height * 2, big.as_slice()),
        None => (width, height, pixels),
    };
    let side = |n: u32| i32::try_from(n).map_err(|_| "Image size exceeds i32".to_string());
    let (width_i32, height_i32) = (side(width)?, side(height)?);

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
    // The language decides whether joined lines get a space (Japanese and Thai do not).
    let language = engine
        .RecognizerLanguage()
        .and_then(|l| l.LanguageTag())
        .map(|t| t.to_string_lossy())
        .unwrap_or_default();
    let lines = read_words(&result)?;
    Ok(layout_ocr(&lines, is_spaceless_language(&language)))
}

/// Every recognised line as its words with their boxes, in the engine's order.
fn read_words(result: &OcrResult) -> Result<Vec<Vec<OcrWord>>, String> {
    let err = |what: &str, e: windows::core::Error| format!("OCR {what} failed: {}", e.message());
    let lines = result.Lines().map_err(|e| err("lines", e))?;
    let count = lines.Size().map_err(|e| err("line count", e))?;
    let mut out = Vec::with_capacity(count as usize);
    for i in 0..count {
        let line = lines.GetAt(i).map_err(|e| err("line read", e))?;
        let words = line.Words().map_err(|e| err("words", e))?;
        let n = words.Size().map_err(|e| err("word count", e))?;
        let mut row = Vec::with_capacity(n as usize);
        for j in 0..n {
            let word = words.GetAt(j).map_err(|e| err("word read", e))?;
            let text = word.Text().map_err(|e| err("word text", e))?;
            let rect = word.BoundingRect().map_err(|e| err("word box", e))?;
            row.push(OcrWord {
                text: text.to_string_lossy(),
                left: rect.X,
                top: rect.Y,
                width: rect.Width,
                height: rect.Height,
            });
        }
        out.push(row);
    }
    Ok(out)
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
#[path = "ocr_tests.rs"]
mod tests;
