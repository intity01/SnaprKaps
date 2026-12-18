//! Works out the build's version for `build.rs`: SemVer from `Cargo.toml`, and a build number
//! that goes up by one with every commit. See `docs/VERSIONING.md`.

use std::path::Path;
use std::process::Command;

pub struct Version {
    /// `0.3.0`
    pub semver: String,
    /// Commits so far; 0 when git or the full history is missing.
    pub build: u32,
    /// Seven characters of the commit, or `dev`.
    pub hash: String,
    /// Built from files that were not committed yet.
    pub modified: bool,
}

impl Version {
    pub fn read(repo: &Path) -> Self {
        let shallow = git(repo, &["rev-parse", "--is-shallow-repository"]);
        let count = git(repo, &["rev-list", "--count", "HEAD"]);
        let changed = git(
            repo,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain",
                "--",
                "crates",
                "assets",
                "Cargo.toml",
                "Cargo.lock",
            ],
        );
        Self {
            semver: std::env::var("CARGO_PKG_VERSION").expect("cargo sets it"),
            build: count
                .filter(|_| shallow.as_deref() == Some("false"))
                .and_then(|n| n.parse().ok())
                .unwrap_or(0),
            hash: git(repo, &["rev-parse", "--short=7", "HEAD"]).unwrap_or_else(|| "dev".into()),
            modified: changed.is_some_and(|files| !files.is_empty()),
        }
    }

    /// `build 183, 0d727bb`, with `, modified` for a build from files not committed yet.
    pub fn detail(&self) -> String {
        let modified = if self.modified { ", modified" } else { "" };
        match self.build {
            0 => format!("{}{modified}", self.hash),
            n => format!("build {n}, {}{modified}", self.hash),
        }
    }

    /// `0.3.0+183.0d727bb`: SemVer with the build as its metadata.
    fn full(&self) -> String {
        let modified = if self.modified { ".modified" } else { "" };
        format!("{}+{}.{}{modified}", self.semver, self.build, self.hash)
    }

    /// Major, minor, patch, build: the four numbers Windows compares.
    fn numbers(&self) -> [u16; 4] {
        let mut parts = self
            .semver
            .split(['.', '-'])
            .map(|n| n.parse().unwrap_or(0));
        let mut next = || parts.next().unwrap_or(0);
        let build = u16::try_from(self.build).unwrap_or(u16::MAX);
        [next(), next(), next(), build]
    }

    /// The data of a `VERSIONINFO` resource: what Properties > Details shows for the exe.
    pub fn resource(&self) -> Vec<u8> {
        let [major, minor, patch, build] = self.numbers();
        let mut fixed = Vec::new();
        let high = u32::from(major) << 16 | u32::from(minor);
        let low = u32::from(patch) << 16 | u32::from(build);
        // Signature, structure version, file and product version, flag mask, flags, NT, app.
        for v in [
            0xFEEF_04BD,
            0x0001_0000,
            high,
            low,
            high,
            low,
            0x3F,
            0,
            0x0004_0004,
            1,
            0,
            0,
            0,
        ] {
            fixed.extend_from_slice(&u32::to_le_bytes(v));
        }
        let strings: Vec<u8> = [
            ("CompanyName", "sakudone.studio".to_string()),
            ("FileDescription", "SnaprKaps".to_string()),
            ("FileVersion", format!("{major}.{minor}.{patch}.{build}")),
            ("InternalName", "SnaprKaps".to_string()),
            ("LegalCopyright", "© 2026 sakudone.studio".to_string()),
            ("OriginalFilename", "SnaprKaps.exe".to_string()),
            ("ProductName", "SnaprKaps".to_string()),
            ("ProductVersion", self.full()),
        ]
        .into_iter()
        .fold(Vec::new(), |mut all, (key, text)| {
            let value = wide(&text);
            push(&mut all, &block(key, 1, value.len() / 2, &value, &[]));
            all
        });
        // US English, Unicode.
        let table = block("040904B0", 1, 0, &[], &strings);
        let mut children = block("StringFileInfo", 1, 0, &[], &table);
        let translation = block("Translation", 0, 4, &[0x09, 0x04, 0xB0, 0x04], &[]);
        push(
            &mut children,
            &block("VarFileInfo", 1, 0, &[], &translation),
        );
        block("VS_VERSION_INFO", 0, fixed.len(), &fixed, &children)
    }
}

fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status.success().then(|| text.trim().to_string())
}

/// Files whose change means another version: every commit adds a line to git's `logs/HEAD`.
/// In a worktree that file is not under `.git`, so git is asked where it is.
pub fn watched(repo: &Path) -> Vec<std::path::PathBuf> {
    let log = git(repo, &["rev-parse", "--git-path", "logs/HEAD"]).map(|p| repo.join(p));
    ["crates", "assets", "Cargo.toml", "Cargo.lock"]
        .map(|p| repo.join(p))
        .into_iter()
        .chain(log)
        .filter(|p| p.exists())
        .collect()
}

fn wide(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().chain([0]);
    units.flat_map(u16::to_le_bytes).collect()
}

/// Appends `part`, starting at a multiple of four bytes.
fn push(out: &mut Vec<u8>, part: &[u8]) {
    out.resize(out.len().next_multiple_of(4), 0);
    out.extend_from_slice(part);
}

/// One version block: length, value length, type (1 = text), key, value, children.
fn block(key: &str, text: u16, value_len: usize, value: &[u8], children: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 2];
    let value_len = u16::try_from(value_len).expect("short version text");
    out.extend_from_slice(&value_len.to_le_bytes());
    out.extend_from_slice(&text.to_le_bytes());
    out.extend_from_slice(&wide(key));
    for part in [value, children] {
        if !part.is_empty() {
            push(&mut out, part);
        }
    }
    let length = u16::try_from(out.len()).expect("short version text");
    out[..2].copy_from_slice(&length.to_le_bytes());
    out
}
