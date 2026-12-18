//! Text rules for OCR layout: which scripts are written without spaces, how two pieces of text
//! are joined, and which first words mark a list item.

/// True when the recognizer language writes words without spaces between them (Japanese,
/// Chinese, Thai, Lao, Khmer, Burmese, Tibetan). `tag` is a BCP-47 tag such as `ja` or `th-TH`.
pub fn is_spaceless_language(tag: &str) -> bool {
    let primary = tag
        .split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        primary.as_str(),
        "ja" | "zh" | "yue" | "th" | "lo" | "km" | "my" | "bo"
    )
}

/// True for a character of a script written without spaces between words.
pub(crate) fn is_spaceless_char(c: char) -> bool {
    matches!(c,
        '\u{3000}'..='\u{303F}'   // CJK symbols and punctuation
        | '\u{3040}'..='\u{30FF}' // Hiragana, Katakana
        | '\u{3400}'..='\u{4DBF}' // CJK extension A
        | '\u{4E00}'..='\u{9FFF}' // CJK unified ideographs
        | '\u{F900}'..='\u{FAFF}' // CJK compatibility ideographs
        | '\u{FF00}'..='\u{FFEF}' // Full-width and half-width forms
        | '\u{0E00}'..='\u{0EFF}' // Thai, Lao
        | '\u{0F00}'..='\u{0FFF}' // Tibetan
        | '\u{1000}'..='\u{109F}' // Myanmar
        | '\u{1780}'..='\u{17FF}' // Khmer
    )
}

/// Width of a character in "narrow" units, for estimating the font size from a word's width:
/// full-width CJK counts 2, combining marks 0, everything else 1.
pub(crate) fn char_units(c: char) -> f32 {
    match c {
        '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}' => 0.0,
        '\u{0300}'..='\u{036F}' => 0.0,
        '\u{3000}'..='\u{30FF}' | '\u{3400}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' => 2.0,
        '\u{FF01}'..='\u{FF60}' => 2.0,
        _ => 1.0,
    }
}

/// The text to put between `left` and `right` when they sit next to each other on a line or
/// across a line break. Spaceless languages get no space where either side is a spaceless
/// character; a word broken with a hyphen at the end of a line keeps the hyphen, no space.
pub(crate) fn joiner(left: &str, right: &str, spaceless: bool, line_break: bool) -> &'static str {
    let (Some(a), Some(b)) = (left.chars().last(), right.chars().next()) else {
        return "";
    };
    if spaceless && (is_spaceless_char(a) || is_spaceless_char(b)) {
        return "";
    }
    if line_break && a == '-' && b.is_alphabetic() {
        let before = left.chars().rev().nth(1);
        if before.is_some_and(char::is_alphabetic) {
            return "";
        }
    }
    " "
}

/// Appends `piece` to `out` with the right joiner.
pub(crate) fn push_joined(out: &mut String, piece: &str, spaceless: bool, line_break: bool) {
    let piece = piece.trim();
    if piece.is_empty() {
        return;
    }
    let sep = joiner(out, piece, spaceless, line_break);
    out.push_str(sep);
    out.push_str(piece);
}

/// True when `word`, the first word of a line, marks a list item: a bullet (• · - * ▪ and
/// similar), or a number or letter followed by `.` or `)` (`1.` `1)` `(1)` `a.` `A)` `ก.`).
pub(crate) fn is_list_marker(word: &str) -> bool {
    const BULLETS: [char; 13] = [
        '•', '·', '-', '*', '▪', '◦', '●', '■', '–', '‣', '○', '・', '►',
    ];
    const GLUED: [char; 7] = ['•', '▪', '◦', '●', '■', '‣', '►'];
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    let rest: Vec<char> = chars.collect();
    if rest.is_empty() {
        return BULLETS.contains(&first);
    }
    if GLUED.contains(&first) && rest.first().is_some_and(|c| c.is_alphanumeric()) {
        return true;
    }
    is_numbered_marker(word)
}

fn is_numbered_marker(word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    let (Some(&last), Some(&first)) = (chars.last(), chars.first()) else {
        return false;
    };
    if last != '.' && last != ')' {
        return false;
    }
    let body: &[char] = if first == '(' && last == ')' {
        &chars[1..chars.len() - 1]
    } else {
        &chars[..chars.len() - 1]
    };
    match body {
        [] => false,
        [c] if c.is_ascii_lowercase() || ('ก'..='ฮ').contains(c) => true,
        [c] if c.is_ascii_uppercase() => last == ')',
        digits => digits.len() <= 3 && digits.iter().all(char::is_ascii_digit),
    }
}

/// True when the text ends a sentence or a heading line (`.` `!` `?` `:` and CJK stops).
pub(crate) fn ends_sentence(text: &str) -> bool {
    let trimmed = text.trim_end_matches(['"', '\'', ')', '”', '’', '」', '』']);
    trimmed
        .chars()
        .last()
        .is_some_and(|c| matches!(c, '.' | '!' | '?' | ':' | '。' | '！' | '？' | '：' | '…'))
}

/// True when the text starts like a new sentence: an upper-case letter or a digit.
pub(crate) fn starts_new(text: &str) -> bool {
    let first = text
        .trim_start_matches(['"', '\'', '(', '“', '‘', '「', '『'])
        .chars()
        .next();
    first.is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())
}
