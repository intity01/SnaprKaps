//! Tests for Windows OCR, including pictures of real text.

use super::*;
use snaprkaps_annotate::shape::Pt;
use snaprkaps_annotate::{export, Doc, Fonts, Image, Rgba, Shape};

fn has_any_ocr_language() -> bool {
    let _ = keep_winrt();
    OcrEngine::AvailableRecognizerLanguages()
        .and_then(|l| l.Size())
        .is_ok_and(|n| n > 0)
}

fn has_latin_ocr_language() -> bool {
    let _ = keep_winrt();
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
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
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

/// Two paragraphs in a left column and one in a right column, drawn with a system font.
#[test]
fn ocr_real_image_paragraphs_and_columns() {
    let Some(fonts) = Fonts::system() else {
        eprintln!("skipped: no system font");
        return;
    };
    let (w, h) = (1000, 300);
    let base = Image::filled(w, h, [255, 255, 255, 255]);
    let mut doc = Doc::new(w, h);
    let mut put = |x: f32, y: f32, text: &str| {
        doc.shapes.push(Shape::Text {
            at: Pt::new(x, y),
            text: text.to_string(),
            size: 26.0,
            color: Rgba(0, 0, 0, 255),
        });
    };
    put(20.0, 20.0, "Windows reads the words in this");
    put(20.0, 56.0, "picture and the app joins the");
    put(20.0, 92.0, "lines into one paragraph.");
    put(20.0, 170.0, "A second paragraph starts here");
    put(20.0, 206.0, "after an empty line.");
    put(560.0, 20.0, "The right column comes after");
    put(560.0, 56.0, "the whole left column has been");
    put(560.0, 92.0, "read from the top down.");
    let img = export::export(&base, &doc, Some(&fonts));
    let res = recognize_bgra(img.width, img.height, &img.data);
    if !has_latin_ocr_language() {
        eprintln!("skipped: no Latin OCR language");
        return;
    }
    let text = res.expect("OCR should succeed with a Latin recognizer installed");
    eprintln!("OCR text: {text:?}");
    let parts: Vec<String> = text.split("\n\n").map(str::to_lowercase).collect();
    assert_eq!(parts.len(), 3, "want three paragraphs: {text:?}");
    assert!(parts.iter().all(|p| !p.contains('\n')), "{text:?}");
    assert!(parts[0].contains("picture and the app") && parts[0].contains("paragraph"));
    assert!(parts[1].contains("second paragraph") && parts[1].contains("empty line"));
    assert!(parts[2].contains("right column") && parts[2].contains("whole left"));
}

/// Read at its own size, Windows gets most of this 12 px text wrong.
#[test]
fn ocr_reads_small_text_and_list_numbers() {
    let Some(fonts) = Fonts::system() else {
        eprintln!("skipped: no system font");
        return;
    };
    let (w, h) = (420, 90);
    let mut doc = Doc::new(w, h);
    for (i, line) in ["1. Meet at the pier at six.", "2. Bring 14 spare cables."]
        .iter()
        .enumerate()
    {
        doc.shapes.push(Shape::Text {
            at: Pt::new(12.0, 14.0 + i as f32 * 22.0),
            text: (*line).to_string(),
            size: 12.0,
            color: Rgba(0, 0, 0, 255),
        });
    }
    let white = Image::filled(w, h, [255, 255, 255, 255]);
    let img = export::export(&white, &doc, Some(&fonts));
    if !has_latin_ocr_language() {
        eprintln!("skipped: no Latin OCR language");
        return;
    }
    let text = recognize_bgra(w, h, &img.data).expect("OCR");
    assert_eq!(
        text,
        "1. Meet at the pier at six.\n2. Bring 14 spare cables."
    );
}
