//! Rules for the local log file: how big it may grow, how many old files are kept, and what a
//! line may contain. The writer lives in the app; the rules live here so they can be tested.

/// One file grows to at most this many bytes before it is rotated.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;
/// Files kept in total: `snaprkaps.log`, `snaprkaps.1.log`, `snaprkaps.2.log`.
pub const KEEP_FILES: usize = 3;
/// A single line is cut to this many characters.
pub const MAX_LINE_CHARS: usize = 500;
pub const FILE_NAME: &str = "snaprkaps.log";

/// True when appending `next_line` bytes to a file of `current` bytes would pass the limit.
/// An empty file always takes the line, so one long line can never rotate forever.
pub const fn needs_rotation(current: u64, next_line: u64) -> bool {
    current > 0 && current + next_line > MAX_FILE_BYTES
}

/// File names from newest to oldest; rotating shifts each one place down and drops the last.
pub fn file_names() -> Vec<String> {
    (0..KEEP_FILES)
        .map(|i| {
            if i == 0 {
                FILE_NAME.to_string()
            } else {
                format!("snaprkaps.{i}.log")
            }
        })
        .collect()
}

/// One line of text: no line breaks or control characters, the home folder replaced by
/// `%USERPROFILE%` (it holds the Windows user name), and cut to `MAX_LINE_CHARS`.
pub fn clean_line(text: &str, home: Option<&str>) -> String {
    let mut s = text.to_string();
    if let Some(h) = home.map(str::trim).filter(|h| h.len() > 3) {
        s = replace_ignore_case(&s, h, "%USERPROFILE%");
    }
    let flat: String = s
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let mut out: String = flat.trim().chars().take(MAX_LINE_CHARS).collect();
    if flat.trim().chars().count() > MAX_LINE_CHARS {
        out.push('…');
    }
    out
}

fn replace_ignore_case(hay: &str, needle: &str, with: &str) -> String {
    let lower_hay = hay.to_lowercase();
    let lower_needle = needle.to_lowercase();
    // Lower-casing can change byte lengths outside ASCII; fall back to an exact replace then.
    if lower_hay.len() != hay.len() || lower_needle.len() != needle.len() {
        return hay.replace(needle, with);
    }
    let mut out = String::with_capacity(hay.len());
    let mut rest = 0;
    while let Some(found) = lower_hay[rest..].find(&lower_needle) {
        let at = rest + found;
        out.push_str(&hay[rest..at]);
        out.push_str(with);
        rest = at + needle.len();
    }
    out.push_str(&hay[rest..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_rotation_at_the_size_limit() {
        assert!(!needs_rotation(0, MAX_FILE_BYTES * 2));
        assert!(!needs_rotation(MAX_FILE_BYTES - 10, 10));
        assert!(needs_rotation(MAX_FILE_BYTES - 10, 11));
        assert!(needs_rotation(MAX_FILE_BYTES, 1));
    }

    #[test]
    fn log_rotation_keeps_three_files() {
        assert_eq!(
            file_names(),
            ["snaprkaps.log", "snaprkaps.1.log", "snaprkaps.2.log"]
        );
    }

    #[test]
    fn log_rotation_line_is_one_clean_line() {
        let home = r"C:\Users\Somchai";
        let line = clean_line(
            "open c:\\users\\somchai\\Pictures\\a.png\r\nnext",
            Some(home),
        );
        assert_eq!(line, r"open %USERPROFILE%\Pictures\a.png  next");
        let long = "x".repeat(MAX_LINE_CHARS + 50);
        let cut = clean_line(&long, None);
        assert_eq!(cut.chars().count(), MAX_LINE_CHARS + 1);
        assert!(cut.ends_with('…'));
        assert_eq!(clean_line("ปุ่ม\tลัด", None), "ปุ่ม ลัด");
    }
}
