//! Which top-level windows are offered as apps to capture. The facts are asked for one at a
//! time, cheapest first, so a window that is ruled out early costs no further queries.

use crate::geometry::Rect;

/// Shell windows that are never an app: the desktop and the taskbar.
const SHELL_CLASSES: [&str; 3] = ["Progman", "WorkerW", "Shell_TrayWnd"];

pub trait WindowFacts {
    fn visible(&self) -> bool;
    fn minimised(&self) -> bool;
    /// A tool window or a click-through window.
    fn tool_or_transparent(&self) -> bool;
    /// The owning process; 0 when unknown.
    fn process_id(&self) -> u32;
    /// Hidden by Windows, for example on another virtual desktop.
    fn cloaked(&self) -> bool;
    fn class_name(&self) -> String;
    fn title(&self) -> String;
    /// The visible frame, when it can be read.
    fn bounds(&self) -> Option<Rect>;
}

/// The window's title (trimmed) and bounds when it is an app window of a process other than
/// `own_pid`.
pub fn app_window(window: &impl WindowFacts, own_pid: u32) -> Option<(String, Rect)> {
    if !window.visible() || window.minimised() || window.tool_or_transparent() {
        return None;
    }
    let pid = window.process_id();
    if pid == 0 || pid == own_pid || window.cloaked() {
        return None;
    }
    if SHELL_CLASSES.contains(&window.class_name().as_str()) {
        return None;
    }
    let title = window.title().trim().to_string();
    if title.is_empty() {
        return None;
    }
    let bounds = window.bounds()?;
    (bounds.width() > 0 && bounds.height() > 0).then_some((title, bounds))
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: u32 = 7;

    #[derive(Clone)]
    struct Fake {
        visible: bool,
        minimised: bool,
        tool: bool,
        pid: u32,
        cloaked: bool,
        class: &'static str,
        title: &'static str,
        bounds: Option<Rect>,
    }

    impl WindowFacts for Fake {
        fn visible(&self) -> bool {
            self.visible
        }
        fn minimised(&self) -> bool {
            self.minimised
        }
        fn tool_or_transparent(&self) -> bool {
            self.tool
        }
        fn process_id(&self) -> u32 {
            self.pid
        }
        fn cloaked(&self) -> bool {
            self.cloaked
        }
        fn class_name(&self) -> String {
            self.class.into()
        }
        fn title(&self) -> String {
            self.title.into()
        }
        fn bounds(&self) -> Option<Rect> {
            self.bounds
        }
    }

    fn browser() -> Fake {
        Fake {
            visible: true,
            minimised: false,
            tool: false,
            pid: 100,
            cloaked: false,
            class: "Chrome_WidgetWin_1",
            title: "  Docs  ",
            bounds: Some(Rect::new(0, 0, 800, 600)),
        }
    }

    #[test]
    fn an_ordinary_window_is_offered_with_its_trimmed_title() {
        let found = app_window(&browser(), OWN);
        assert_eq!(found, Some(("Docs".into(), Rect::new(0, 0, 800, 600))));
    }

    type Change = fn(&mut Fake);

    #[test]
    fn every_rule_rules_a_window_out() {
        let changes: [(&str, Change); 11] = [
            ("hidden", |w| w.visible = false),
            ("minimised", |w| w.minimised = true),
            ("tool window", |w| w.tool = true),
            ("unknown process", |w| w.pid = 0),
            ("SnaprKaps itself", |w| w.pid = OWN),
            ("cloaked", |w| w.cloaked = true),
            ("desktop", |w| w.class = "Progman"),
            ("taskbar", |w| w.class = "Shell_TrayWnd"),
            ("blank title", |w| w.title = "   "),
            ("no bounds", |w| w.bounds = None),
            ("empty bounds", |w| w.bounds = Some(Rect::new(5, 5, 5, 90))),
        ];
        for (rule, change) in changes {
            let mut window = browser();
            change(&mut window);
            assert_eq!(app_window(&window, OWN), None, "{rule}");
        }
    }
}
