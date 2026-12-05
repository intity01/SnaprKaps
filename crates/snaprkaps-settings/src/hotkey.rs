//! Hotkeys written as text, like `Ctrl+Alt+S`.

/// Where a shortcut operates; determines whether single keys like `V` or `1` are allowed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyScope {
    Global,
    CaptureBar,
    Editor,
}

/// A shortcut: modifiers plus one Windows virtual-key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
        Self::ctrl_alt(b'S')
    }
}

pub const VK_BACKSPACE: u32 = 0x08;
pub const VK_TAB: u32 = 0x09;
pub const VK_PAUSE: u32 = 0x13;
pub const VK_ESCAPE: u32 = 0x1B;
pub const VK_SPACE: u32 = 0x20;
pub const VK_PRINT_SCREEN: u32 = 0x2C;
pub const VK_INSERT: u32 = 0x2D;
pub const VK_DELETE: u32 = 0x2E;
pub const VK_F1: u32 = 0x70;
pub const VK_F13: u32 = 0x7C;
pub const VK_F24: u32 = 0x87;
pub const VK_OEM_PLUS: u32 = 0xBB;
pub const VK_OEM_MINUS: u32 = 0xBD;

pub const DEFAULT_FULLSCREEN: Hotkey = Hotkey::ctrl_alt(b'F');
pub const DEFAULT_REPEAT: Hotkey = Hotkey::ctrl_alt(b'R');
pub const DEFAULT_LAST_EDITOR: Hotkey = Hotkey::ctrl_alt(b'E');
pub const DEFAULT_RECORD: Hotkey = Hotkey::ctrl_alt(b'V');

/// Named keys besides letters, digits and F1–F24.
const NAMED: [(&str, u32); 15] = [
    ("printscreen", VK_PRINT_SCREEN),
    ("prtsc", VK_PRINT_SCREEN),
    ("space", VK_SPACE),
    ("insert", VK_INSERT),
    ("pause", VK_PAUSE),
    ("home", 0x24),
    ("end", 0x23),
    ("delete", VK_DELETE),
    ("del", VK_DELETE),
    ("esc", VK_ESCAPE),
    ("escape", VK_ESCAPE),
    ("backspace", VK_BACKSPACE),
    ("tab", VK_TAB),
    ("plus", VK_OEM_PLUS),
    ("minus", VK_OEM_MINUS),
];

impl Hotkey {
    pub const fn ctrl_alt(ch: u8) -> Self {
        Self {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            vk: ch as u32,
        }
    }

    pub const fn ctrl(ch: u8) -> Self {
        Self {
            ctrl: true,
            alt: false,
            shift: false,
            win: false,
            vk: ch as u32,
        }
    }

    pub const fn ctrl_shift(ch: u8) -> Self {
        Self {
            ctrl: true,
            alt: false,
            shift: true,
            win: false,
            vk: ch as u32,
        }
    }

    pub const fn plain(vk: u32) -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            win: false,
            vk,
        }
    }

    /// Parses a global hotkey (`Ctrl+Alt+S`, `Win+Shift+F2`, `PrintScreen`, `Pause`, `F13`–`F24`).
    pub fn parse(text: &str) -> Result<Self, String> {
        Self::parse_in(text, KeyScope::Global)
    }

    /// Parses a shortcut in `scope`.
    ///
    /// For [`KeyScope::Global`], a key on its own (without `Ctrl`, `Alt` or `Win`) is allowed only
    /// for `PrintScreen`, `Pause`, and `F13`–`F24`, so plain letters cannot swallow typing.
    pub fn parse_in(text: &str, scope: KeyScope) -> Result<Self, String> {
        let mut k = Self::plain(0);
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
        if scope == KeyScope::Global && !(k.ctrl || k.alt || k.win || global_alone_ok(k.vk)) {
            return Err(format!(
                "\"{text}\" needs Ctrl, Alt or Win (only PrintScreen, Pause, and F13–F24 work alone)"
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

pub fn global_alone_ok(vk: u32) -> bool {
    vk == VK_PRINT_SCREEN || vk == VK_PAUSE || (VK_F13..=VK_F24).contains(&vk)
}

fn key_code(lower: &str) -> Option<u32> {
    if lower == "+" || lower == "=" || lower == "equal" {
        return Some(VK_OEM_PLUS);
    }
    if lower == "-" {
        return Some(VK_OEM_MINUS);
    }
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
        VK_SPACE => "Space".into(),
        VK_INSERT => "Insert".into(),
        VK_PAUSE => "Pause".into(),
        0x24 => "Home".into(),
        0x23 => "End".into(),
        VK_DELETE => "Delete".into(),
        VK_ESCAPE => "Esc".into(),
        VK_BACKSPACE => "Backspace".into(),
        VK_TAB => "Tab".into(),
        VK_OEM_PLUS => "Plus".into(),
        VK_OEM_MINUS => "Minus".into(),
        v => format!("0x{v:02X}"),
    }
}

#[cfg(test)]
mod tests {
    use super::{Hotkey, KeyScope};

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
        assert_eq!(Hotkey::parse("Pause").unwrap().vk, 0x13);
        assert_eq!(Hotkey::parse("F13").unwrap().vk, 0x7C);
        assert_eq!(Hotkey::parse("Alt+1").unwrap().vk, b'1' as u32);
        assert_eq!(
            Hotkey::parse_in("V", KeyScope::Editor).unwrap().label(),
            "V"
        );
        assert_eq!(
            Hotkey::parse_in("Esc", KeyScope::CaptureBar)
                .unwrap()
                .label(),
            "Esc"
        );
    }

    #[test]
    fn rejects_bad_hotkeys() {
        for bad in [
            "",
            "Ctrl+Alt",
            "S",
            "Shift+S",
            "F1",
            "Shift+F5",
            "Ctrl+S+D",
            "Ctrl+Nope",
            "Ctrl++S",
            "F25",
        ] {
            assert!(Hotkey::parse(bad).is_err(), "{bad:?} should be rejected");
        }
    }
}
