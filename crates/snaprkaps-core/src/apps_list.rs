//! Grouping and ordering open desktop application windows by `pinned_apps` and z-order.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppWindow {
    pub hwnd: isize,
    pub exe_name: String,
    pub display_name: String,
    pub title: String,
    pub z_order: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppGroup {
    pub exe_name: String,
    pub display_name: String,
    pub windows: Vec<AppWindow>,
}

/// Groups open windows by `exe_name` (keeping z-order within each group, topmost first),
/// placing currently open `pinned_apps` first in pinned order, then the rest by z-order.
pub fn group_and_order(windows: Vec<AppWindow>, pinned_apps: &[String]) -> Vec<AppGroup> {
    let mut windows = windows;
    windows.sort_by_key(|w| w.z_order);

    let mut groups: Vec<AppGroup> = Vec::new();
    for w in windows {
        let key = w.exe_name.to_ascii_lowercase();
        if let Some(g) = groups.iter_mut().find(|g| g.exe_name == key) {
            g.windows.push(w);
        } else {
            groups.push(AppGroup {
                exe_name: key,
                display_name: w.display_name.clone(),
                windows: vec![w],
            });
        }
    }

    let mut ordered = Vec::with_capacity(groups.len());
    for pin in pinned_apps {
        let pin_lower = pin.trim().to_ascii_lowercase();
        if pin_lower.is_empty() {
            continue;
        }
        if let Some(pos) = groups.iter().position(|g| g.exe_name == pin_lower) {
            ordered.push(groups.remove(pos));
        }
    }
    ordered.extend(groups);
    ordered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(hwnd: isize, exe: &str, title: &str, z: usize) -> AppWindow {
        AppWindow {
            hwnd,
            exe_name: exe.to_string(),
            display_name: exe.trim_end_matches(".exe").to_string(),
            title: title.to_string(),
            z_order: z,
        }
    }

    #[test]
    fn groups_windows_keeping_topmost_first_and_orders_pinned_apps() {
        let windows = vec![
            win(10, "Code.exe", "SnaprKaps", 0),
            win(20, "Brave.exe", "Docs", 1),
            win(30, "notepad.exe", "notes.txt", 2),
            win(21, "brave.exe", "Video", 3),
        ];
        let pinned = vec![
            "notepad.exe".into(),
            "slack.exe".into(), // closed: must not appear
            "BRAVE.EXE".into(),
        ];

        let groups = group_and_order(windows, &pinned);
        let names: Vec<&str> = groups.iter().map(|g| g.exe_name.as_str()).collect();
        assert_eq!(names, vec!["notepad.exe", "brave.exe", "code.exe"]);
        assert_eq!(groups[1].windows.len(), 2);
        assert_eq!(
            groups[1].windows[0].hwnd, 20,
            "topmost Brave window must be first"
        );
        assert_eq!(groups[1].windows[1].hwnd, 21);
    }
}
