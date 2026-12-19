//! Win32 virtual-key codes to egui keys, and UTF-16 `WM_CHAR` units to text.

use egui::Key;

/// The egui key for a virtual-key code, if egui has one.
pub fn key(vk: u16) -> Option<Key> {
    Some(match vk {
        0x08 => Key::Backspace,
        0x09 => Key::Tab,
        0x0D => Key::Enter,
        0x1B => Key::Escape,
        0x20 => Key::Space,
        0x21 => Key::PageUp,
        0x22 => Key::PageDown,
        0x23 => Key::End,
        0x24 => Key::Home,
        0x25 => Key::ArrowLeft,
        0x26 => Key::ArrowUp,
        0x27 => Key::ArrowRight,
        0x28 => Key::ArrowDown,
        0x2D => Key::Insert,
        0x2E => Key::Delete,
        0x30..=0x39 => return Key::from_name(&char::from(vk as u8).to_string()),
        0x41..=0x5A => return Key::from_name(&char::from(vk as u8).to_string()),
        0x70..=0x7B => return Key::from_name(&format!("F{}", vk - 0x6F)),
        0xBB => Key::Plus,
        0xBD => Key::Minus,
        _ => return None,
    })
}

/// Joins UTF-16 code units from `WM_CHAR` into characters, holding a high surrogate
/// until its pair arrives.
#[derive(Default)]
pub struct Utf16 {
    high: Option<u16>,
}

impl Utf16 {
    /// The character completed by `unit`, if it is printable text.
    pub fn push(&mut self, unit: u16) -> Option<char> {
        let c = match (self.high.take(), unit) {
            (_, 0xD800..=0xDBFF) => {
                self.high = Some(unit);
                return None;
            }
            (Some(h), 0xDC00..=0xDFFF) => char::decode_utf16([h, unit]).next()?.ok()?,
            (_, u) => char::from_u32(u as u32)?,
        };
        (!c.is_control()).then_some(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_digits_and_function_keys_map() {
        assert_eq!(key(0x41), Some(Key::A));
        assert_eq!(key(0x5A), Some(Key::Z));
        assert_eq!(key(0x37), Some(Key::Num7));
        assert_eq!(key(0x7B), Some(Key::F12));
        assert_eq!(key(0x2E), Some(Key::Delete));
        assert_eq!(key(0xFF), None);
    }

    #[test]
    fn surrogate_pairs_and_control_chars() {
        let mut u = Utf16::default();
        assert_eq!(u.push('ท' as u16), Some('ท'));
        let mut buf = [0u16; 2];
        let emoji = '😀'.encode_utf16(&mut buf);
        assert_eq!(u.push(emoji[0]), None);
        assert_eq!(u.push(emoji[1]), Some('😀'));
        assert_eq!(u.push(0x08), None, "backspace is a key, not text");
        assert_eq!(u.push(0x16), None, "Ctrl+V's control char is not text");
    }
}
