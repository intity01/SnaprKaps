//! Repository rules that once cost a debugging round, checked on every `cargo test`.

use std::fs;
use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(workspace().join(rel)).expect("a file the repo keeps")
}

/// The value of the first `key = "value"` or `key: value` line.
fn value_of(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let l = l.trim();
        let rest = l.strip_prefix(key)?.trim_start();
        let rest = rest.strip_prefix('=').or_else(|| rest.strip_prefix(':'))?;
        Some(rest.trim().trim_matches('"').to_string())
    })
}

/// Local and CI clippy must be the same compiler: a lint that is a warning on one and an
/// error on the other failed CI once (SNAPR-002).
#[test]
fn the_toolchain_file_and_ci_use_the_same_rust() {
    let pinned = value_of(&read("rust-toolchain.toml"), "channel").expect("channel");
    let ci = value_of(&read(".github/workflows/ci.yml"), "toolchain").expect("toolchain");
    assert_eq!(pinned, ci, "rust-toolchain.toml and ci.yml disagree");
    assert!(
        pinned.split('.').count() == 3,
        "pin an exact version, not {pinned}"
    );
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = entry.path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

/// egui-directx11 0.8 hits `unreachable!` in `update_partial` for colour images, which aborts
/// SnaprKaps (panic = abort). The editor must only replace whole textures.
#[test]
fn the_editor_never_updates_part_of_a_texture() {
    let mut files = Vec::new();
    rust_files(&workspace().join("crates/snaprkaps-editor"), &mut files);
    assert!(!files.is_empty());
    let needle = ["set", "_partial"].concat();
    for f in files {
        let text = fs::read_to_string(&f).expect("readable");
        assert!(!text.contains(&needle), "{} uses {needle}", f.display());
    }
}
