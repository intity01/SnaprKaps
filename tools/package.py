"""Build the installer and the Microsoft Store package from target/release/SnaprKaps.exe.

  python tools/package.py installer   target/package/SnaprKaps-Setup.exe
  python tools/package.py msix        target/package/SnaprKaps.msix
  python tools/package.py all         both

  --exe <path>       package another build
  --allow-modified   accept a build with changes that were never committed (to try things out only)

Build the exe first: cargo build --release --locked -p snaprkaps-app
The version comes from Cargo.toml, and an exe with another version is refused. The steps around
this are in docs/RELEASING.md. Nothing is installed or sent anywhere.
"""
import argparse
import ctypes
import hashlib
import os
import pathlib
import shutil
import subprocess
import sys
from xml.sax.saxutils import escape

import third_party
import version

ROOT = version.ROOT
OUT = ROOT / "target" / "package"
KITS = pathlib.Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"), "Windows Kits", "10", "bin")
# From Partner Center > Product identity. Without them the package gets test values, which the Store refuses.
IDENTITY = {
    "NAME": ("SNAPRKAPS_STORE_NAME", "SnaprKaps.Test"),
    "PUBLISHER": ("SNAPRKAPS_STORE_PUBLISHER", "CN=SnaprKaps Test"),
    "PUBLISHER_NAME": ("SNAPRKAPS_STORE_PUBLISHER_NAME", "SnaprKaps Test"),
}


class Stop(Exception):
    """A reason not to make a package, told to the person in one line."""


def product_version(exe):
    """The "Product version" in an exe's Properties > Details, e.g. 0.3.1+184.c3e29b3."""
    api = ctypes.windll.version
    size = api.GetFileVersionInfoSizeW(str(exe), None)
    data = ctypes.create_string_buffer(size)
    value, length = ctypes.c_void_p(), ctypes.c_uint()
    if not size or not api.GetFileVersionInfoW(str(exe), 0, size, data):
        raise Stop(f"{exe} has no version details; build it with the MSVC toolchain")
    if not api.VerQueryValueW(data, r"\VarFileInfo\Translation", ctypes.byref(value), ctypes.byref(length)):
        raise Stop(f"{exe} has no version language")
    language, page = (ctypes.c_ushort * 2).from_address(value.value)
    key = rf"\StringFileInfo\{language:04x}{page:04x}\ProductVersion"
    if not api.VerQueryValueW(data, key, ctypes.byref(value), ctypes.byref(length)):
        raise Stop(f"{exe} has no product version")
    return ctypes.wstring_at(value.value).strip()


def checked_version(exe, allow_modified):
    """Cargo.toml's version, once the exe is known to be a build of it that may leave this PC."""
    wanted = ".".join(map(str, version.current()))
    if not exe.is_file():
        raise Stop(f"{exe} is missing: cargo build --release --locked -p snaprkaps-app")
    found = product_version(exe)
    if found.split("+")[0] != wanted:
        raise Stop(f"{exe.name} is {found}, but Cargo.toml says {wanted}: build it again")
    if allow_modified:
        return wanted
    if found.endswith(".modified"):
        raise Stop(f"{exe.name} is {found}: commit first, then build (docs/VERSIONING.md)")
    if "+0." in found:
        raise Stop(f"{exe.name} has no build number: it needs the full git history (fetch-depth: 0)")
    return wanted


def run(*command):
    done = subprocess.run([str(c) for c in command], cwd=ROOT, capture_output=True, text=True, errors="replace")
    if done.returncode:
        raise Stop(f"{pathlib.Path(command[0]).name} failed:\n{(done.stdout + done.stderr)[-3000:]}")


def find_iscc():
    places = [os.environ.get("ISCC"), shutil.which("ISCC")]
    for base in ("ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"):
        folder = pathlib.Path(os.environ.get(base, ""))
        places.append((folder / "Programs" if base == "LOCALAPPDATA" else folder) / "Inno Setup 6" / "ISCC.exe")
    for place in filter(None, places):
        if pathlib.Path(place).is_file():
            return place
    raise Stop("Inno Setup 6 is missing: https://jrsoftware.org/isdl.php (or set ISCC)")


def find_kit(name):
    """A tool of the newest Windows SDK."""
    found = sorted(KITS.glob(f"10.*/x64/{name}"), key=lambda p: [int(n) for n in p.parts[-3].split(".")])
    if not found:
        raise Stop(f"{name} is missing: install the Windows SDK")
    return found[-1]


def write_notices():
    path = OUT / "THIRD-PARTY-NOTICES.txt"
    path.write_text(third_party.notices()[0], encoding="utf-8", newline="\r\n")
    return path


def installer(exe, number, *defines):
    run(find_iscc(), "/Qp", f"/DAppVersion={number}", f"/DSourceExe={exe}", f"/DNotices={write_notices()}",
        f"/DOutputDir={OUT}", *defines, ROOT / "installer" / "SnaprKaps.iss")
    return OUT / "SnaprKaps-Setup.exe"


def msix(exe, number):
    layout, package = OUT / "msix-layout", OUT / "SnaprKaps.msix"
    shutil.rmtree(layout, ignore_errors=True)
    shutil.copytree(ROOT / "msix" / "Assets", layout / "Assets")
    shutil.copy2(exe, layout / "SnaprKaps.exe")
    shutil.copy2(write_notices(), layout)
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        shutil.copy2(ROOT / name, layout / f"{name}.txt")

    # An unset GitHub variable arrives as an empty string.
    values = {key: os.environ.get(name) or test for key, (name, test) in IDENTITY.items()}
    real = [bool(os.environ.get(name)) for name, _ in IDENTITY.values()]
    if any(real) and not all(real):
        raise Stop("set all three of " + ", ".join(name for name, _ in IDENTITY.values()) + ", or none")
    values["VERSION"] = f"{number}.0"  # The Store keeps the fourth number for itself.
    manifest = (ROOT / "msix" / "AppxManifest.xml").read_text("utf-8")
    for key, value in values.items():
        manifest = manifest.replace("{{" + key + "}}", escape(value, {'"': "&quot;"}))
    (layout / "AppxManifest.xml").write_text(manifest, encoding="utf-8")

    # resources.pri lets Windows pick the scale- and targetsize- images. Everything goes into one:
    # without <packaging> makepri does not split it into resource packs.
    makepri, config = find_kit("makepri.exe"), OUT / "priconfig.xml"
    run(makepri, "createconfig", "/o", "/pv", "10.0.0", "/dq", "en-US", "/cf", config)
    text = config.read_text("utf-8")
    head, rest = text.split("<packaging>", 1)
    config.write_text(head + rest.split("</packaging>", 1)[1], encoding="utf-8")
    run(makepri, "new", "/o", "/pr", layout, "/cf", config, "/mn", layout / "AppxManifest.xml",
        "/of", layout / "resources.pri")
    run(find_kit("makeappx.exe"), "pack", "/o", "/d", layout, "/p", package)
    if not all(real):
        print("note: test identity; the Store needs the values from Partner Center (docs/RELEASING.md)")
    return package


def main(args):
    sys.stdout.reconfigure(encoding="utf-8")
    cli = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    cli.add_argument("what", choices=("installer", "msix", "all"))
    cli.add_argument("--exe", type=pathlib.Path, default=ROOT / "target" / "release" / "SnaprKaps.exe")
    cli.add_argument("--allow-modified", action="store_true")
    opts = cli.parse_args(args)
    exe = opts.exe.resolve()
    try:
        number = checked_version(exe, opts.allow_modified)
        OUT.mkdir(parents=True, exist_ok=True)
        makers = {"installer": [installer], "msix": [msix], "all": [installer, msix]}[opts.what]
        for make in makers:
            made = make(exe, number)
            digest = hashlib.sha256(made.read_bytes()).hexdigest()
            print(f"{made.relative_to(ROOT)}  {number}  {made.stat().st_size / 1e6:.1f} MB  SHA-256 {digest}")
    except Stop as why:
        print(f"FAIL {why}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
