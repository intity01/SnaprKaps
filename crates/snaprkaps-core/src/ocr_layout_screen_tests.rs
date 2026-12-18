//! Layout tests for screenshots that are not prose: code, labels, settings pages, chats and
//! centred text. Same sizes as `ocr_layout_tests`.

use super::layout_ocr;
use super::tests::ln;

#[test]
fn ocr_screen_code_keeps_one_line_per_line() {
    let lines = [
        ln(0.0, 0.0, "let x = 5;"),
        ln(0.0, 28.0, "let y = 6;"),
        ln(0.0, 56.0, "println!(\"{}\", x);"),
    ];
    assert_eq!(
        layout_ocr(&lines, false),
        "let x = 5;\nlet y = 6;\nprintln!(\"{}\", x);"
    );
}

#[test]
fn ocr_screen_short_labels_keep_one_line_per_line() {
    let lines = [
        ln(0.0, 0.0, "Inbox"),
        ln(0.0, 32.0, "Sent"),
        ln(0.0, 64.0, "Drafts"),
        ln(0.0, 96.0, "Archive"),
    ];
    assert_eq!(layout_ocr(&lines, false), "Inbox\nSent\nDrafts\nArchive");
}

#[test]
fn ocr_screen_settings_labels_stay_with_their_values() {
    let rows = [
        ("Brightness", "80%"),
        ("Resolution", "1920x1080"),
        ("Night light", "Off"),
        ("Scale", "150%"),
    ];
    let lines: Vec<_> = rows
        .iter()
        .enumerate()
        .flat_map(|(i, (label, value))| {
            let y = 32.0 * i as f32;
            [ln(0.0, y, label), ln(400.0, y, value)]
        })
        .collect();
    assert_eq!(
        layout_ocr(&lines, false),
        "Brightness 80%\nResolution 1920x1080\nNight light Off\nScale 150%"
    );
}

#[test]
fn ocr_screen_chat_bubbles_keep_their_order() {
    let lines = [
        ln(0.0, 0.0, "Are you coming to the meeting today?"),
        ln(500.0, 30.0, "Yes, I will be there at ten."),
        ln(0.0, 60.0, "Great, bring the printed slides please."),
        ln(500.0, 90.0, "Sure, I have them in my bag."),
    ];
    assert_eq!(
        layout_ocr(&lines, false),
        "Are you coming to the meeting today?\nYes, I will be there at ten.\n\
         Great, bring the printed slides please.\nSure, I have them in my bag."
    );
}

#[test]
fn ocr_screen_centred_lines_join_into_one_paragraph() {
    let centred = |y: f32, text: &str| {
        let width = ln(0.0, 0.0, text).last().map_or(0.0, |w| w.left + w.width);
        ln(300.0 - width / 2.0, y, text)
    };
    let lines = [
        centred(0.0, "Thank you all for coming to the launch of"),
        centred(28.0, "our new offline screenshot tool"),
    ];
    assert_eq!(
        layout_ocr(&lines, false),
        "Thank you all for coming to the launch of our new offline screenshot tool"
    );
}

#[test]
fn ocr_screen_one_ocr_line_split_at_a_small_gap_still_joins() {
    let mut first = ln(0.0, 0.0, "The quick brown fox jumps over");
    let tail = ln(
        first.last().map_or(0.0, |w| w.left + w.width) + 10.0,
        0.0,
        "the lazy",
    );
    let lines = [
        std::mem::take(&mut first),
        tail,
        ln(0.0, 28.0, "dog and keeps running until the end."),
    ];
    assert_eq!(
        layout_ocr(&lines, false),
        "The quick brown fox jumps over the lazy dog and keeps running until the end."
    );
}
