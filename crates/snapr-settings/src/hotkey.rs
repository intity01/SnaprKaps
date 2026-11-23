//! Hotkeys written as text, like `Ctrl+Alt+S`.

/// A global hotkey: modifiers plus one Windows virtual-key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub vk: u32,
}

impl Default for Hotkey {
    /// Ctrl+Alt+S.
    fn default() -> Self {
        Self {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            vk: b'S' as u32,
        }
    }
}

const VK_PRINT_SCREEN: u32 = 0x2C;
const VK_F1: u32 = 0x70;

/// Named keys besides letters, digits and F1–F24.
const NAMED: [(&str, u32); 8] = [
    ("printscreen", VK_PRINT_SCREEN),
    ("prtsc", VK_PRINT_SCREEN),
    ("space", 0x20),
    ("insert", 0x2D),
    ("pause", 0x13),
    ("home", 0x24),
    ("end", 0x23),
    ("delete", 0x2E),
];

impl Hotkey {
    /// Parses `Ctrl+Alt+S`, `Win+Shift+F2`, `PrintScreen`… Modifiers and key names ignore
    /// case. A key on its own is only allowed for Print Screen and F1–F24, so a plain letter
    /// cannot swallow typing everywhere.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut k = Hotkey {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
            vk: 0,
        };
        for part in text.split('+').map(str::trim) {
            let lower = part.to_ascii_lowercase();
            match lower.as_str() {
                "ctrl" | "control" => k.ctrl = true,
                "alt" => k.alt = true,
                "shift" => k.shift = true,
                "win" | "windows" => k.win = true,
                "" => return Err(format!("\"{text}\" has an empty part")),
                _ => {
                    if k.vk != 0 {
                        return Err(format!("\"{text}\" has more than one key"));
                    }
                    k.vk = key_code(&lower).ok_or_else(|| format!("unknown key \"{part}\""))?;
                }
            }
        }
        if k.vk == 0 {
            return Err(format!("\"{text}\" has no key, only modifiers"));
        }
        let alone_ok = k.vk == VK_PRINT_SCREEN || (VK_F1..VK_F1 + 24).contains(&k.vk);
        if !(k.ctrl || k.alt || k.win || alone_ok) {
            return Err(format!(
                "\"{text}\" needs Ctrl, Alt or Win (only Print Screen and F-keys work alone)"
            ));
        }
        Ok(k)
    }

    /// The canonical text, e.g. `Ctrl+Alt+S`.
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for (on, name) in [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.win, "Win"),
        ] {
            if on {
                parts.push(name.into());
            }
        }
        parts.push(key_name(self.vk));
        parts.join("+")
    }
}

fn key_code(lower: &str) -> Option<u32> {
    let b = lower.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit()) {
        return Some(b[0].to_ascii_uppercase() as u32);
    }
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
        return (1..=24).contains(&n).then_some(VK_F1 + n - 1);
    }
    NAMED.iter().find(|(n, _)| *n == lower).map(|(_, vk)| *vk)
}

fn key_name(vk: u32) -> String {
    match vk {
        v if (b'A' as u32..=b'Z' as u32).contains(&v)
            || (b'0' as u32..=b'9' as u32).contains(&v) =>
        {
            char::from(v as u8).to_string()
        }
        v if (VK_F1..VK_F1 + 24).contains(&v) => format!("F{}", v - VK_F1 + 1),
        VK_PRINT_SCREEN => "PrintScreen".into(),
        0x20 => "Space".into(),
        0x2D => "Insert".into(),
        0x13 => "Pause".into(),
        0x24 => "Home".into(),
        0x23 => "End".into(),
        0x2E => "Delete".into(),
        v => format!("0x{v:02X}"),
    }
}

#[cfg(test)]
mod tests {
    use super::Hotkey;

    #[test]
    fn parses_and_prints() {
        let k = Hotkey::parse("ctrl + alt + s").unwrap();
        assert_eq!(k, Hotkey::default());
        assert_eq!(k.label(), "Ctrl+Alt+S");
        assert_eq!(
            Hotkey::parse("Win+Shift+F2").unwrap().label(),
            "Shift+Win+F2"
        );
        assert_eq!(Hotkey::parse("PrintScreen").unwrap().vk, 0x2C);
        assert_eq!(Hotkey::parse("F13").unwrap().vk, 0x7C);
        assert_eq!(Hotkey::parse("Alt+1").unwrap().vk, b'1' as u32);
    }

    #[test]
    fn rejects_bad_hotkeys() {
        for bad in [
            "",
            "Ctrl+Alt",
            "S",
            "Shift+S",
            "Ctrl+S+D",
            "Ctrl+Nope",
            "Ctrl++S",
            "F25",
        ] {
            assert!(Hotkey::parse(bad).is_err(), "{bad:?} should be rejected");
        }
    }
}
