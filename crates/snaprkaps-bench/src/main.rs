//! Measures capture latency the way a user feels it, for SnaprKaps and for the Windows Snipping
//! Tool, with the same synthetic keypress and drag; and, for SnaprKaps, the toast, the editor,
//! pen frames, memory and auto-save.
//!
//! It **moves your mouse and presses keys**: do not touch the mouse while it runs.

#[cfg(windows)]
mod app;
mod checks;
mod clip_read;
#[cfg(windows)]
mod editor;
mod extra;
#[cfg(windows)]
mod extras;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod process;
mod report;
#[cfg(windows)]
mod run;
#[cfg(windows)]
mod target;
#[cfg(windows)]
mod watch;

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Snapr,
    SnippingTool,
}

/// What to measure for SnaprKaps. Captures with auto-save off always run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scenario {
    /// A second SnaprKaps run with auto-save on (to a temporary folder).
    pub autosave: bool,
    /// Editor rounds after the captures: click the toast, draw with the pen, close.
    pub editor: bool,
    /// Full-screen captures with the frame on (default and blurred background).
    pub frame: bool,
    /// Clicks on a covered window's app button, with the frame off and on.
    pub app_button: bool,
    /// The settings window opened from the tray menu.
    pub settings: bool,
}

impl Scenario {
    const ALL: Scenario = Scenario {
        autosave: true,
        editor: true,
        frame: true,
        app_button: true,
        settings: true,
    };
}

#[derive(Debug)]
pub struct Args {
    pub runs: usize,
    pub json: Option<PathBuf>,
    pub assert: bool,
    pub targets: Vec<Target>,
    pub app: Option<PathBuf>,
    /// Do not pass `--settings` (SnaprKaps from before SNAPR-002 knows only `--trace`).
    pub no_settings: bool,
    /// Do not wait for the toast after a capture (SnaprKaps from before SNAPR-002 has none).
    pub no_toast: bool,
    pub scenario: Scenario,
}

impl Args {
    pub fn parse(mut it: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut a = Args {
            runs: 20,
            json: None,
            assert: false,
            targets: vec![Target::Snapr],
            app: None,
            no_settings: false,
            no_toast: false,
            scenario: Scenario::default(),
        };
        while let Some(arg) = it.next() {
            let mut value = |name: &str| it.next().ok_or(format!("{name} needs a value"));
            match arg.as_str() {
                "--runs" => {
                    a.runs = value("--runs")?
                        .parse()
                        .map_err(|_| "--runs needs a number")?
                }
                "--json" => a.json = Some(value("--json")?.into()),
                "--app" => a.app = Some(value("--app")?.into()),
                "--assert" => a.assert = true,
                "--no-settings" => a.no_settings = true,
                "--no-toast" => a.no_toast = true,
                "--target" => {
                    a.targets = match value("--target")?.as_str() {
                        "snaprkaps" | "SnaprKaps" => vec![Target::Snapr],
                        "snippingtool" => vec![Target::SnippingTool],
                        "both" => vec![Target::Snapr, Target::SnippingTool],
                        t => return Err(format!("unknown target: {t}")),
                    }
                }
                "--scenario" => {
                    let s = &mut a.scenario;
                    match value("--scenario")?.as_str() {
                        "capture" => {}
                        "autosave" => s.autosave = true,
                        "editor" => s.editor = true,
                        "frame" => s.frame = true,
                        "app" => s.app_button = true,
                        "settings" => s.settings = true,
                        "all" => *s = Scenario::ALL,
                        t => return Err(format!("unknown scenario: {t}")),
                    }
                }
                other => return Err(format!("unknown argument: {other}")),
            }
        }
        if a.runs == 0 {
            return Err("--runs must be at least 1".into());
        }
        Ok(a)
    }
}

const USAGE: &str = "usage: snaprkaps-bench [--runs N] [--target snaprkaps|snippingtool|both] \
[--scenario capture|autosave|editor|frame|app|settings|all]... [--json out.json] [--assert] [--app path\\to\\SnaprKaps.exe] [--no-settings] [--no-toast]";

#[cfg(windows)]
fn main() {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            std::process::exit(2);
        }
    };
    std::process::exit(run::main(args));
}

#[cfg(not(windows))]
fn main() {
    eprintln!("snaprkaps-bench runs on Windows 11 only.");
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(a: &[&str]) -> Result<Args, String> {
        Args::parse(a.iter().map(|s| s.to_string()))
    }

    #[test]
    fn defaults_and_flags() {
        let a = parse(&[]).unwrap();
        assert_eq!(
            (a.runs, a.assert, a.targets.clone(), a.scenario),
            (20, false, vec![Target::Snapr], Scenario::default())
        );
        let a = parse(&[
            "--runs", "5", "--target", "both", "--assert", "--json", "o.json",
        ])
        .unwrap();
        assert_eq!(a.runs, 5);
        assert!(a.assert);
        assert_eq!(a.targets, vec![Target::Snapr, Target::SnippingTool]);
        assert!(!a.no_settings);
        assert!(parse(&["--no-settings"]).unwrap().no_settings);
        assert!(!a.no_toast);
        assert!(parse(&["--no-toast"]).unwrap().no_toast);
        assert!(parse(&["--runs", "0"]).is_err());
        assert!(parse(&["--target", "paint"]).is_err());
    }

    #[test]
    fn scenarios_add_up() {
        assert_eq!(
            parse(&["--scenario", "all"]).unwrap().scenario,
            Scenario::ALL
        );
        let mut every = Vec::new();
        for name in ["editor", "autosave", "frame", "app", "settings"] {
            every.extend(["--scenario", name]);
        }
        assert_eq!(parse(&every).unwrap().scenario, Scenario::ALL);
        let s = parse(&["--scenario", "capture"]).unwrap();
        assert_eq!(s.scenario, Scenario::default());
        assert!(parse(&["--scenario", "video"]).is_err());
    }
}
