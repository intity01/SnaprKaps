//! Audio-device list that unfolds under the setup row: one row per device, one click picks.

use windows::Win32::Foundation::RECT;

use super::{scale_px, BarButton, BarCmd, BtnKind, DeviceMenu, MAX_MENU_DEVICES};

/// Logical height of one list row.
const ITEM_H: i32 = 28;
/// Narrowest the bar becomes while the list is open, so long device names stay readable.
const MIN_MENU_W: i32 = 280;

/// Appends the device rows below a row of height `top_h`; returns the new `(width, height)`.
pub(super) fn append_device_menu(
    menu: &DeviceMenu,
    thai: bool,
    dpi: u32,
    width: i32,
    top_h: i32,
    buttons: &mut Vec<BarButton>,
) -> (i32, i32) {
    let s = |v: i32| scale_px(v, dpi);
    let width = width.max(s(MIN_MENU_W));
    let default_lbl = match (menu.loopback, thai) {
        (true, true) => "ลำโพงเริ่มต้นของ Windows",
        (true, false) => "Windows default speakers",
        (false, true) => "ไมค์เริ่มต้นของ Windows",
        (false, false) => "Windows default mic",
    };
    let names = std::iter::once(default_lbl)
        .chain(menu.names.iter().map(String::as_str).take(MAX_MENU_DEVICES));
    let mut y = top_h + s(6);
    for (i, name) in names.enumerate() {
        let selected = match menu.selected {
            None => i == 0,
            Some(sel) => i == sel + 1,
        };
        buttons.push(BarButton {
            rect: RECT {
                left: s(8),
                top: y,
                right: width - s(8),
                bottom: y + s(ITEM_H),
            },
            label: clip(name, 44),
            icon: None,
            tooltip: String::new(),
            kind: BtnKind::MenuItem { selected },
            cmd: BarCmd::PickDevice(i),
        });
        y += s(ITEM_H);
    }
    (width, y + s(6))
}

/// Shortens `name` to `max` characters, ending in an ellipsis when cut.
fn clip(name: &str, max: usize) -> String {
    if name.chars().count() <= max {
        return name.to_string();
    }
    let mut out: String = name.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(n: usize, selected: Option<usize>) -> DeviceMenu {
        DeviceMenu {
            loopback: false,
            names: (0..n).map(|i| format!("Mic {i}")).collect(),
            selected,
        }
    }

    #[test]
    fn lists_default_first_then_every_device_and_marks_the_pick() {
        let mut btns = Vec::new();
        let (w, h) = append_device_menu(&menu(2, Some(1)), false, 96, 200, 40, &mut btns);
        assert_eq!(w, MIN_MENU_W);
        assert_eq!(h, 40 + 6 + 3 * ITEM_H + 6);
        let picks: Vec<_> = btns.iter().map(|b| b.cmd).collect();
        assert_eq!(
            picks,
            [
                BarCmd::PickDevice(0),
                BarCmd::PickDevice(1),
                BarCmd::PickDevice(2)
            ]
        );
        let sel: Vec<_> = btns
            .iter()
            .map(|b| b.kind == BtnKind::MenuItem { selected: true })
            .collect();
        assert_eq!(sel, [false, false, true]);
        assert_eq!(btns[0].label, "Windows default mic");
    }

    #[test]
    fn default_is_marked_when_nothing_is_picked_and_rows_do_not_overlap() {
        let mut btns = Vec::new();
        append_device_menu(&menu(3, None), true, 144, 600, 60, &mut btns);
        assert_eq!(btns[0].kind, BtnKind::MenuItem { selected: true });
        for pair in btns.windows(2) {
            assert!(pair[0].rect.bottom <= pair[1].rect.top);
        }
        assert!(btns.iter().all(|b| b.rect.right == 600 - scale_px(8, 144)));
        assert_eq!(clip("abcdef", 4), "abc…");
        assert_eq!(clip("abc", 4), "abc");
    }

    #[test]
    fn caps_the_list_at_what_the_command_encoding_carries() {
        let mut btns = Vec::new();
        append_device_menu(&menu(80, None), false, 96, 300, 40, &mut btns);
        assert_eq!(btns.len(), MAX_MENU_DEVICES + 1);
        let last = btns.last().map(|b| b.cmd);
        assert_eq!(
            BarCmd::decode(last.map_or(0, BarCmd::encode)),
            Some(BarCmd::PickDevice(MAX_MENU_DEVICES))
        );
    }
}
