//! Measures capture latency the way a user feels it, for snapr and for the Windows Snipping
//! Tool, with the same synthetic keypress and drag.
//!
//! It **moves your mouse and presses keys**: do not touch the mouse while it runs.

#[cfg(windows)]
mod input;
#[cfg(windows)]
mod process;
mod report;
#[cfg(windows)]
mod run;
#[cfg(windows)]
mod watch;

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Snapr,
    SnippingTool,
}

#[derive(Debug)]
pub struct Args {
    pub runs: usize,
    pub json: Option<PathBuf>,
    pub assert: bool,
    pub targets: Vec<Target>,
    pub app: Option<PathBuf>,
}

impl Args {
    pub fn parse(mut it: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut a = Args {
            runs: 20,
            json: None,
            assert: false,
            targets: vec![Target::Snapr],
            app: None,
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
                "--target" => {
                    a.targets = match value("--target")?.as_str() {
                        "snapr" => vec![Target::Snapr],
                        "snippingtool" => vec![Target::SnippingTool],
                        "both" => vec![Target::Snapr, Target::SnippingTool],
                        t => return Err(format!("unknown target: {t}")),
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

const USAGE: &str = "usage: snapr-bench [--runs N] [--target snapr|snippingtool|both] \
[--json out.json] [--assert] [--app path\\to\\snapr.exe]";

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
    eprintln!("snapr-bench runs on Windows 11 only.");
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
            (a.runs, a.assert, a.targets.clone()),
            (20, false, vec![Target::Snapr])
        );
        let a = parse(&[
            "--runs", "5", "--target", "both", "--assert", "--json", "o.json",
        ])
        .unwrap();
        assert_eq!(a.runs, 5);
        assert!(a.assert);
        assert_eq!(a.targets, vec![Target::Snapr, Target::SnippingTool]);
        assert!(parse(&["--runs", "0"]).is_err());
        assert!(parse(&["--target", "paint"]).is_err());
    }
}
