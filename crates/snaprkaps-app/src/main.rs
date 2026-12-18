//! SnaprKaps: press the hotkey, drag, release, and the image is on the clipboard.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod applog;
#[cfg(windows)]
mod borderless_access;
#[cfg(windows)]
mod config;
#[cfg(windows)]
mod fade_win;
#[cfg(windows)]
mod host;
#[cfg(windows)]
mod host_ui;
#[cfg(windows)]
mod hotkey;
#[cfg(windows)]
mod legacy_proc;
#[cfg(all(test, windows))]
mod live_bench;
#[cfg(windows)]
mod migrate;
#[cfg(windows)]
mod pixels;
#[cfg(windows)]
mod prefs_rpc;
#[cfg(windows)]
mod rec;
#[cfg(windows)]
mod reveal;
#[cfg(windows)]
mod startup_notice;
#[cfg(windows)]
mod startup_win;
#[cfg(windows)]
mod toast;
mod toast_close;
#[cfg(windows)]
mod toast_draw;
#[cfg(windows)]
mod trace;
#[cfg(windows)]
mod tray;
mod win_keys;

#[cfg(windows)]
fn main() {
    let opts = match Options::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(msg) => {
            eprintln!("{msg}\n\nusage: SnaprKaps [--trace <file.jsonl>] [--settings <file.toml>]");
            std::process::exit(2);
        }
    };
    let ran = host::run(opts);
    applog::flush();
    if let Err(e) = ran {
        host::fatal(&format!("SnaprKaps could not start:\n{e}"));
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("SnaprKaps runs on Windows 11 only.");
    std::process::exit(1);
}

/// Command-line options.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Append one JSON line of timings per capture to this file (used by snaprkaps-bench).
    pub trace: Option<std::path::PathBuf>,
    /// Read this settings file instead of `%APPDATA%\SnaprKaps\settings.toml`.
    pub settings: Option<std::path::PathBuf>,
}

impl Options {
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut o = Options::default();
        while let Some(a) = args.next() {
            match a.as_str() {
                "--trace" => o.trace = Some(args.next().ok_or("--trace needs a file")?.into()),
                "--settings" => {
                    o.settings = Some(args.next().ok_or("--settings needs a file")?.into())
                }
                other => return Err(format!("unknown argument: {other}")),
            }
        }
        Ok(o)
    }
}

#[cfg(test)]
mod tests {
    use super::Options;

    fn parse(a: &[&str]) -> Result<Options, String> {
        Options::parse(a.iter().map(|s| s.to_string()))
    }

    #[test]
    fn parses_trace_and_rejects_unknown() {
        assert_eq!(parse(&[]).unwrap(), Options::default());
        assert_eq!(
            parse(&["--trace", "t.jsonl"])
                .unwrap()
                .trace
                .unwrap()
                .to_str(),
            Some("t.jsonl")
        );
        assert!(parse(&["--trace"]).is_err());
        assert_eq!(
            parse(&["--settings", "s.toml"]).unwrap().settings,
            Some("s.toml".into())
        );
        assert!(parse(&["--settings"]).is_err());
        assert!(parse(&["--nope"]).is_err());
    }
}
