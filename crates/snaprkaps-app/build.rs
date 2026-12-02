//! Embeds `assets/icon/snaprkaps.ico` in `SnaprKaps.exe` as icon resource 1, and exports
//! `SNAPRKAPS_GIT_HASH` for the About page.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
/// The resource id the app and editor load; Explorer shows the first icon group.
const APP_ICON_ID: u16 = 1;

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    let ico_path = manifest.join("../../assets/icon/snaprkaps.ico");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", ico_path.display());
    emit_git_hash(&manifest);

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        println!("cargo:warning=SnaprKaps.exe gets its icon only when built with the MSVC linker");
        return;
    }
    let ico = fs::read(&ico_path).expect("assets/icon/snaprkaps.ico is part of the repository");
    let res =
        PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets it")).join("snaprkaps-icon.res");
    fs::write(&res, resource_file(&ico)).expect("OUT_DIR is writable");
    println!("cargo:rustc-link-arg-bins={}", res.display());
}

fn emit_git_hash(manifest: &Path) {
    let repo = manifest.join("../..");
    println!(
        "cargo:rerun-if-changed={}",
        repo.join(".git/HEAD").display()
    );
    let hash = Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .current_dir(&repo)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "dev".to_string());
    println!("cargo:rustc-env=SNAPRKAPS_GIT_HASH={hash}");
}

/// Turns an `.ico` file into one `RT_ICON` per image plus the `RT_GROUP_ICON` that lists them.
fn resource_file(ico: &[u8]) -> Vec<u8> {
    let u16_at = |at: usize| u16::from_le_bytes([ico[at], ico[at + 1]]);
    let u32_at = |at: usize| u32::from(u16_at(at)) | u32::from(u16_at(at + 2)) << 16;
    (u16_at(0) == 0 && u16_at(2) == 1)
        .then_some(())
        .expect("snaprkaps.ico must be a valid ICO file");
    let count = u16_at(4);

    // Every .res file starts with an empty resource.
    let mut out = Vec::new();
    push_resource(&mut out, 0, 0, 0, &[]);
    let mut group = Vec::new();
    for value in [0, 1, count] {
        group.extend_from_slice(&value.to_le_bytes());
    }
    for index in 0..count {
        let entry = 6 + 16 * usize::from(index);
        let length = u32_at(entry + 8) as usize;
        let offset = u32_at(entry + 12) as usize;
        let id = index + 1;
        push_resource(&mut out, RT_ICON, id, 0x1010, &ico[offset..offset + length]);
        // A group entry is the .ico directory entry with the file offset replaced by the id.
        group.extend_from_slice(&ico[entry..entry + 12]);
        group.extend_from_slice(&id.to_le_bytes());
    }
    push_resource(&mut out, RT_GROUP_ICON, APP_ICON_ID, 0x1030, &group);
    out
}

/// Appends one resource: header with numeric type and name, then data padded to four bytes.
fn push_resource(out: &mut Vec<u8>, kind: u16, name: u16, flags: u16, data: &[u8]) {
    let length = u32::try_from(data.len()).expect("an icon image is far below 4 GiB");
    let language: u16 = if kind == 0 { 0 } else { 0x0409 };
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&32u32.to_le_bytes());
    for value in [0xFFFF, kind, 0xFFFF, name] {
        out.extend_from_slice(&u16::to_le_bytes(value));
    }
    out.extend_from_slice(&0u32.to_le_bytes()); // data version
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&language.to_le_bytes());
    out.extend_from_slice(&[0; 8]); // version, characteristics
    out.extend_from_slice(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
