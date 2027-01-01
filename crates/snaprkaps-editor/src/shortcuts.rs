//! The editor's keyboard shortcuts, taken from `[editor_keys]`.

use egui::{Key, Modifiers};
use snaprkaps_annotate::Tool;
use snaprkaps_settings::{EditorShortcuts, Hotkey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Tool(Tool),
    Undo,
    Redo,
    Copy,
    Save,
    ZoomFit,
    ZoomActual,
    ZoomIn,
    ZoomOut,
    Delete,
    Deselect,
    /// A quarter turn; true is clockwise.
    Turn(bool),
}

/// The shortcut that selects `tool`.
pub fn tool_key(keys: &EditorShortcuts, tool: Tool) -> Hotkey {
    match tool {
        Tool::Select => keys.select,
        Tool::Arrow => keys.arrow,
        Tool::Rect => keys.rect,
        Tool::Pen => keys.pen,
        Tool::Highlight => keys.highlighter,
        Tool::Text => keys.text,
        Tool::Step => keys.step,
        Tool::Blur => keys.blur,
        Tool::Pixelate => keys.pixelate,
        Tool::Crop => keys.crop,
    }
}

/// egui has no Windows-key modifier, so a shortcut using it cannot reach an editor window.
fn chord(k: Hotkey) -> Option<(Modifiers, Key)> {
    if k.win {
        return None;
    }
    let key = crate::keys::key(u16::try_from(k.vk).ok()?)?;
    let mut m = Modifiers::NONE;
    for (on, flag) in [
        (k.ctrl, Modifiers::COMMAND),
        (k.alt, Modifiers::ALT),
        (k.shift, Modifiers::SHIFT),
    ] {
        if on {
            m |= flag;
        }
    }
    Some((m, key))
}

fn count(m: Modifiers) -> u8 {
    u8::from(m.command) + u8::from(m.alt) + u8::from(m.shift)
}

/// Every chord with what it does, those with the most modifiers first: egui lets a chord match
/// even when extra Shift or Alt are held, so `Ctrl+Shift+Z` has to be tried before `Ctrl+Z`.
pub fn bindings(keys: &EditorShortcuts) -> Vec<(Modifiers, Key, Command)> {
    let mut chosen: Vec<(Modifiers, Key, Command)> = Tool::ALL
        .into_iter()
        .map(|t| (tool_key(keys, t), Command::Tool(t)))
        .chain([
            (keys.undo, Command::Undo),
            (keys.redo, Command::Redo),
            (keys.copy, Command::Copy),
            (keys.save, Command::Save),
            (keys.zoom_fit, Command::ZoomFit),
            (keys.zoom_actual, Command::ZoomActual),
            (keys.delete, Command::Delete),
            (keys.deselect, Command::Deselect),
        ])
        .filter_map(|(k, c)| chord(k).map(|(m, key)| (m, key, c)))
        .collect();

    // Extra chords that have no setting; a chord the user assigned to something else wins.
    let ctrl = Modifiers::COMMAND;
    let mut aliases = vec![
        (ctrl, Key::Plus, Command::ZoomIn),
        (ctrl | Modifiers::SHIFT, Key::Plus, Command::ZoomIn),
        (ctrl, Key::Minus, Command::ZoomOut),
        (ctrl, Key::R, Command::Turn(true)),
        (ctrl | Modifiers::SHIFT, Key::R, Command::Turn(false)),
    ];
    if keys.redo == EditorShortcuts::default().redo {
        aliases.push((ctrl | Modifiers::SHIFT, Key::Z, Command::Redo));
    }
    if keys.delete == EditorShortcuts::default().delete {
        aliases.push((Modifiers::NONE, Key::Backspace, Command::Delete));
    }
    for (m, key, command) in aliases {
        if !chosen.iter().any(|(cm, ck, _)| *cm == m && *ck == key) {
            chosen.push((m, key, command));
        }
    }
    chosen.sort_by_key(|(m, _, _)| std::cmp::Reverse(count(*m)));
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(keys: &EditorShortcuts, m: Modifiers, k: Key) -> Option<Command> {
        bindings(keys)
            .into_iter()
            .find(|(bm, bk, _)| *bm == m && *bk == k)
            .map(|(_, _, c)| c)
    }

    #[test]
    fn defaults_keep_the_editor_shortcuts_it_always_had() {
        let d = EditorShortcuts::default();
        for t in Tool::ALL {
            assert_eq!(tool_key(&d, t).vk, t.key() as u32, "{t:?}");
        }
        let ctrl = Modifiers::COMMAND;
        assert_eq!(find(&d, ctrl, Key::Z), Some(Command::Undo));
        assert_eq!(find(&d, ctrl, Key::Y), Some(Command::Redo));
        assert_eq!(
            find(&d, ctrl | Modifiers::SHIFT, Key::Z),
            Some(Command::Redo)
        );
        assert_eq!(find(&d, ctrl, Key::C), Some(Command::Copy));
        assert_eq!(find(&d, ctrl, Key::S), Some(Command::Save));
        assert_eq!(find(&d, ctrl, Key::Num0), Some(Command::ZoomFit));
        assert_eq!(
            find(&d, Modifiers::NONE, Key::Backspace),
            Some(Command::Delete)
        );
        assert_eq!(
            find(&d, Modifiers::NONE, Key::Escape),
            Some(Command::Deselect)
        );
        let order: Vec<u8> = bindings(&d).iter().map(|(m, _, _)| count(*m)).collect();
        assert!(order.windows(2).all(|w| w[0] >= w[1]));
    }

    #[test]
    fn changed_keys_replace_the_old_ones_and_drop_their_aliases() {
        let mut keys = EditorShortcuts {
            pen: Hotkey::plain(u32::from(b'Q')),
            redo: Hotkey::ctrl(b'R'),
            delete: Hotkey::plain(u32::from(b'X')),
            ..Default::default()
        };
        assert_eq!(
            find(&keys, Modifiers::NONE, Key::Q),
            Some(Command::Tool(Tool::Pen))
        );
        assert_eq!(find(&keys, Modifiers::NONE, Key::P), None);
        assert_eq!(
            find(&keys, Modifiers::COMMAND | Modifiers::SHIFT, Key::Z),
            None
        );
        assert_eq!(find(&keys, Modifiers::NONE, Key::Backspace), None);
        keys.pen = Hotkey::plain(0x08);
        keys.delete = EditorShortcuts::default().delete;
        assert_eq!(
            find(&keys, Modifiers::NONE, Key::Backspace),
            Some(Command::Tool(Tool::Pen))
        );
    }

    #[test]
    fn a_windows_key_shortcut_is_left_out() {
        let keys = EditorShortcuts {
            copy: Hotkey {
                win: true,
                ..Hotkey::ctrl(b'C')
            },
            ..Default::default()
        };
        assert!(!bindings(&keys).iter().any(|(_, _, c)| *c == Command::Copy));
    }
}
