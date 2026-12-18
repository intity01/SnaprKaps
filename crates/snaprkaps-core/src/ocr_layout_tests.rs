//! Layout tests on made-up word boxes. Body text is 20 px high, one narrow character is 10 px
//! wide, words are 6 px apart and lines are 28 px apart (top to top).

use super::{layout_ocr, OcrWord};
use crate::ocr_text::{is_list_marker, is_spaceless_language};

/// A line of words separated by single spaces, starting at (`x`, `y`), at `scale` × body size.
pub(super) fn ln_scaled(x: f32, y: f32, text: &str, scale: f32) -> Vec<OcrWord> {
    let mut left = x;
    let mut out = Vec::new();
    for w in text.split(' ').filter(|w| !w.is_empty()) {
        let units: f32 = w.chars().map(crate::ocr_text::char_units).sum();
        let width = units * 10.0 * scale;
        out.push(OcrWord {
            text: w.to_string(),
            left,
            top: y,
            width,
            height: 20.0 * scale,
        });
        left += width + 6.0 * scale;
    }
    out
}

pub(super) fn ln(x: f32, y: f32, text: &str) -> Vec<OcrWord> {
    ln_scaled(x, y, text, 1.0)
}

fn layout(lines: &[Vec<OcrWord>]) -> String {
    layout_ocr(lines, false)
}

#[test]
fn ocr_layout_wrapped_paragraph() {
    let lines = [
        ln(0.0, 0.0, "The quick brown fox jumps over the lazy"),
        ln(0.0, 28.0, "dog and keeps running until the end of"),
        ln(0.0, 56.0, "the field."),
    ];
    assert_eq!(
        layout(&lines),
        "The quick brown fox jumps over the lazy dog and keeps running until the end of the field."
    );
}

#[test]
fn ocr_layout_two_paragraphs() {
    let lines = [
        ln(0.0, 0.0, "First paragraph has two lines of text"),
        ln(0.0, 28.0, "and it ends right about here and"),
        ln(0.0, 76.0, "second paragraph starts after a gap"),
        ln(0.0, 104.0, "and also wraps."),
    ];
    assert_eq!(
        layout(&lines),
        "First paragraph has two lines of text and it ends right about here and\n\n\
         second paragraph starts after a gap and also wraps."
    );
}

#[test]
fn ocr_layout_indent_starts_paragraph() {
    let lines = [
        ln(40.0, 0.0, "Indented first line of the opening part"),
        ln(0.0, 28.0, "continues on the second line and the third"),
        ln(0.0, 56.0, "line is full width as well, ending in"),
        ln(40.0, 84.0, "another indented line that starts the"),
        ln(0.0, 112.0, "next one and wraps back to the margin."),
    ];
    assert_eq!(
        layout(&lines),
        "Indented first line of the opening part continues on the second line and the third \
         line is full width as well, ending in\n\n\
         another indented line that starts the next one and wraps back to the margin."
    );
}

#[test]
fn ocr_layout_short_line_then_new_sentence_ends_paragraph() {
    let lines = [
        ln(0.0, 0.0, "This ends early."),
        ln(0.0, 28.0, "Next one starts on a new line with more"),
        ln(0.0, 56.0, "words."),
    ];
    assert_eq!(
        layout(&lines),
        "This ends early.\n\nNext one starts on a new line with more words."
    );
}

#[test]
fn ocr_layout_bigger_text_is_its_own_paragraph() {
    let lines = [
        ln_scaled(0.0, 0.0, "Results of the quarterly survey", 1.6),
        ln(
            0.0,
            36.0,
            "Most people liked the new layout and said it was easy",
        ),
        ln(0.0, 64.0, "to read on a small screen."),
    ];
    assert_eq!(
        layout(&lines),
        "Results of the quarterly survey\n\n\
         Most people liked the new layout and said it was easy to read on a small screen."
    );
}

const LEFT: [&str; 3] = [
    "Left column text begins here and goes",
    "on for a few lines before it stops",
    "at the bottom of the left side.",
];
const RIGHT: [&str; 3] = [
    "Right column text is read only after",
    "the whole left column has been read",
    "from top to bottom.",
];
const COLUMNS: &str = "Left column text begins here and goes on for a few lines before it \
    stops at the bottom of the left side.\n\nRight column text is read only after the whole \
    left column has been read from top to bottom.";

#[test]
fn ocr_layout_two_columns() {
    let mut lines = Vec::new();
    for i in 0..3 {
        let y = 28.0 * i as f32;
        lines.push(ln(0.0, y, LEFT[i]));
        lines.push(ln(400.0, y, RIGHT[i]));
    }
    assert_eq!(layout(&lines), COLUMNS);
}

#[test]
fn ocr_layout_line_across_gutter_is_split() {
    let lines: Vec<_> = (0..3)
        .map(|i| {
            let y = 28.0 * i as f32;
            let mut row = ln(0.0, y, LEFT[i]);
            row.extend(ln(400.0, y, RIGHT[i]));
            row
        })
        .collect();
    assert_eq!(layout(&lines), COLUMNS);
}

#[test]
fn ocr_layout_title_over_two_columns() {
    let mut lines = vec![ln(
        0.0,
        0.0,
        "A title that runs across both columns of the page",
    )];
    for i in 0..3 {
        let y = 48.0 + 28.0 * i as f32;
        lines.push(ln(0.0, y, LEFT[i]));
        lines.push(ln(400.0, y, RIGHT[i]));
    }
    let want = format!("A title that runs across both columns of the page\n\n{COLUMNS}");
    assert_eq!(layout(&lines), want);
}

#[test]
fn ocr_layout_bullet_list_wrapped() {
    let lines = [
        ln(0.0, 0.0, "Things to pack:"),
        ln(0.0, 40.0, "• Passport and tickets"),
        ln(0.0, 68.0, "• A warm coat that folds small enough to"),
        ln(16.0, 96.0, "fit in the bag"),
        ln(0.0, 124.0, "• Charger"),
    ];
    assert_eq!(
        layout(&lines),
        "Things to pack:\n\n• Passport and tickets\n\
         • A warm coat that folds small enough to fit in the bag\n• Charger"
    );
}

#[test]
fn ocr_layout_numbered_list() {
    let lines = [
        ln(0.0, 0.0, "1. Open the app"),
        ln(0.0, 28.0, "2. Press the capture key and drag over"),
        ln(26.0, 56.0, "the text"),
        ln(0.0, 84.0, "3) Copy the text"),
        ln(0.0, 112.0, "a. Paste it into Word"),
    ];
    assert_eq!(
        layout(&lines),
        "1. Open the app\n2. Press the capture key and drag over the text\n\
         3) Copy the text\na. Paste it into Word"
    );
}

#[test]
fn ocr_layout_one_line() {
    assert_eq!(layout(&[ln(5.0, 5.0, "Hello world")]), "Hello world");
}

#[test]
fn ocr_layout_empty() {
    assert_eq!(layout(&[]), "");
    assert_eq!(layout(&[Vec::new(), Vec::new()]), "");
    assert_eq!(layout(&[ln(0.0, 0.0, "   ")]), "");
}

#[test]
fn ocr_layout_japanese() {
    let ja = |y: f32, words: &[&str]| ln(0.0, y, &words.join(" "));
    let lines = [
        ja(0.0, &["今日", "は", "いい", "天気", "です", "が"]),
        ja(28.0, &["明日", "は", "雨", "です。"]),
    ];
    assert_eq!(
        layout_ocr(&lines, true),
        "今日はいい天気ですが明日は雨です。"
    );
    let mixed = [ja(0.0, &["Windows", "11", "の", "画面"])];
    assert_eq!(layout_ocr(&mixed, true), "Windows 11の画面");
}

#[test]
fn ocr_layout_hyphen_at_line_end_is_kept_without_space() {
    let lines = [
        ln(0.0, 0.0, "The scanner reads the page and the infor-"),
        ln(0.0, 28.0, "mation comes back as text."),
    ];
    assert_eq!(
        layout(&lines),
        "The scanner reads the page and the infor-mation comes back as text."
    );
}

#[test]
fn ocr_text_language_and_markers() {
    for tag in ["ja", "ja-JP", "zh-Hans-CN", "th-TH"] {
        assert!(is_spaceless_language(tag), "{tag}");
    }
    for tag in ["en-US", "ko", "fr", ""] {
        assert!(!is_spaceless_language(tag), "{tag}");
    }
    for m in [
        "•", "·", "-", "*", "▪", "1.", "12)", "(3)", "a.", "b)", "A)", "ก.", "•Item",
    ] {
        assert!(is_list_marker(m), "{m}");
    }
    for w in ["J.", "2026.", "-5", "word", "a", "1", "e.g.", ""] {
        assert!(!is_list_marker(w), "{w}");
    }
}
