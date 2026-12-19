"""SNAPR-006 DoD: the installer and the Store package are right. Installs nothing.

Run after `python tools/package.py all`. Setup's "close the running copy" step is tried with stand-in
windows under other class names, so a SnaprKaps in use on this PC is never touched.
  --break   package a manifest with a wrong element; the check must then fail (negative control)
"""
import hashlib
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
import package  # noqa: E402
import version  # noqa: E402

NUMBER = ".".join(map(str, version.current()))
EXE = ROOT / "target" / "release" / "SnaprKaps.exe"
NS = {
    "f": "http://schemas.microsoft.com/appx/manifest/foundation/windows10",
    "desktop": "http://schemas.microsoft.com/appx/manifest/desktop/windows10",
}
# A stand-in for SnaprKaps: hidden main window, and a visible one when asked. Exits 0 on WM_CLOSE.
STAND_IN = r"""
import ctypes, sys
from ctypes import wintypes as w
u = ctypes.windll.user32
P = ctypes.WINFUNCTYPE(ctypes.c_ssize_t, w.HWND, w.UINT, w.WPARAM, w.LPARAM)
u.DefWindowProcW.argtypes = [w.HWND, w.UINT, w.WPARAM, w.LPARAM]
u.DefWindowProcW.restype = ctypes.c_ssize_t
def proc(h, m, a, b):
    if m == 2: u.PostQuitMessage(0)
    return u.DefWindowProcW(h, m, a, b)
keep = P(proc)
class WC(ctypes.Structure):
    _fields_ = [("s", w.UINT), ("p", P), ("a", ctypes.c_int), ("b", ctypes.c_int), ("i", w.HANDLE), ("ic", w.HANDLE),
                ("c", w.HANDLE), ("bg", w.HANDLE), ("m", w.LPCWSTR), ("n", w.LPCWSTR)]
u.CreateWindowExW.restype = w.HWND
for i, name in enumerate(sys.argv[1:]):
    u.RegisterClassW(ctypes.byref(WC(p=keep, n=name)))
    style = 0x10000000 if i else 0
    u.CreateWindowExW(0x08000080, name, "stand-in", style, -900, -900, 50, 50, None, None, None, None)
print("ready", flush=True)
m = w.MSG()
while u.GetMessageW(ctypes.byref(m), None, 0, 0) > 0:
    u.DispatchMessageW(ctypes.byref(m))
"""
problems = []


def expect(ok, what):
    print(("ok    " if ok else "FAIL  ") + what)
    if not ok:
        problems.append(what)


def source(path, pattern):
    """A name the app itself uses, read from its source."""
    return re.search(pattern, (ROOT / path).read_text("utf-8"))[1]


def check_names():
    iss = (ROOT / "installer" / "SnaprKaps.iss").read_text("utf-8")
    for path, pattern in (
        ("crates/snaprkaps-app/src/host.rs", r'lpszClassName: w!\("(.+?)"\)'),
        ("crates/snaprkaps-editor/src/win.rs", r'const CLASS: PCWSTR = w!\("(.+?)"\)'),
        ("crates/snaprkaps-app/src/rec/win.rs", r'lpszClassName: w!\("(.+?)"\)'),
        ("crates/snaprkaps-settings/src/channel.rs", r'Self::Installed => r"(.+?)"'),
        ("crates/snaprkaps-settings/src/startup.rs", r'RUN_VALUE_NAME: &str = "(.+?)"'),
    ):
        name = source(path, pattern)
        expect(name in iss, f"installer uses the app's name {name}")


def check_msix(path):
    with zipfile.ZipFile(path) as z:
        names = z.namelist()
        manifest = z.read("AppxManifest.xml").decode("utf-8")
        exe = z.read("SnaprKaps.exe")
    tree = ET.fromstring(manifest)
    identity = tree.find("f:Identity", NS).attrib
    expect(identity["Version"] == f"{NUMBER}.0", f"MSIX version is {identity['Version']}")
    expect(not re.search(r"{{[A-Z_]+}}", manifest), "every manifest value is filled in")
    expect(hashlib.sha256(exe).digest() == hashlib.sha256(EXE.read_bytes()).digest(), "MSIX holds the built exe")
    expect("resources.pri" in names, "MSIX has resources.pri")
    expect(not any("update" in n.lower() for n in names), "MSIX has no updater")
    task = tree.find(".//desktop:StartupTask", NS).attrib["TaskId"]
    expect(task == source("crates/snaprkaps-settings/src/startup.rs", r'STARTUP_TASK_ID: &str = "(.+?)"'),
           f"StartupTask is the app's {task}")


def stand_in(python, env, *classes):
    process = subprocess.Popen([python, "-c", STAND_IN, *classes], stdout=subprocess.PIPE, text=True, env=env)
    if process.stdout.readline().strip() != "ready":
        raise RuntimeError("the stand-in window did not start")
    return process


def check_running_copy(tmp):
    """Runs a test build of Setup that stops in PrepareToInstall, before anything is installed."""
    main, window = f"SnaprKapsTest.main{os.getpid()}", f"SnaprKapsTest.window{os.getpid()}"
    package.OUT = tmp
    setup = package.installer(EXE, NUMBER, "/DSelfTest", f"/DMainClass={main}", f"/DWindowClass={window}",
                              f"/DRecordClass={window}rec")
    # A dev build is recognised by its folder: ...\target\release\x.exe.
    dev = tmp / "target" / "release"
    dev.mkdir(parents=True)
    home = pathlib.Path(sys.base_prefix)
    for f in [home / "python.exe", *home.glob("python3*.dll"), *home.glob("vcruntime*.dll")]:
        shutil.copy2(f, dev)
    here = str(home / "python.exe")
    cases = (
        ("removing leaves a copy in another folder alone", here, (main, window), "go on=1 closed=0", False),
        ("removing closes the copy in its own folder", here, (main,), "go on=1 closed=1", True),
        ("nothing running", None, (), "go on=1 closed=0", None),
        ("a running copy is closed", here, (main,), "go on=1 closed=1", True),
        ("an open editor stops Setup", here, (main, window), "go on=0 closed=0", False),
        ("a recording stops Setup", here, (main, window + "rec"), "go on=0 closed=0", False),
        ("a dev build is left alone", str(dev / "python.exe"), (main, window), "go on=1 closed=0", False),
    )
    for what, python, classes, wanted, closes in cases:
        result = tmp / "result.txt"
        result.unlink(missing_ok=True)
        process = python and stand_in(python, {**os.environ, "PYTHONHOME": str(home)}, *classes)
        try:
            only = {"another": tmp, "its": home}.get(what.split(" in ")[-1].split()[0])
            subprocess.run([str(setup), "/VERYSILENT", "/SUPPRESSMSGBOXES", f"/ResultFile={result}",
                            f"/OnlyIn={only or ''}"], timeout=60)
            said = result.read_text("utf-8-sig") if result.is_file() else "nothing"
            gone = process and process.poll() is not None
            expect(said == wanted and (process is None or gone == closes), f"{what}: {said}")
        finally:
            if process:
                process.kill()
                process.wait()


def check_refusals():
    real = package.product_version
    for found in ("9.9.9+5.abcdef0", f"{NUMBER}+5.abcdef0.modified", f"{NUMBER}+0.abcdef0"):
        package.product_version = lambda _exe, found=found: found
        try:
            package.checked_version(EXE, False)
            expect(False, f"refuses an exe that says {found}")
        except package.Stop:
            expect(True, f"refuses an exe that says {found}")
    package.product_version = real


def broken():
    """makeappx must refuse a manifest that breaks the schema."""
    layout = package.OUT / "msix-layout"
    manifest = layout / "AppxManifest.xml"
    good = manifest.read_text("utf-8")
    manifest.write_text(good.replace("<Capabilities>", "<Capabilities><Nonsense />"), "utf-8")
    try:
        with tempfile.TemporaryDirectory() as tmp:
            package.run(package.find_kit("makeappx.exe"), "pack", "/o", "/d", layout, "/p", pathlib.Path(tmp, "x.msix"))
    except package.Stop as why:
        print(f"FAIL  makeappx rejected the broken manifest\n{str(why)[-300:]}")
        return 1
    finally:
        manifest.write_text(good, "utf-8")
    print("makeappx accepted a broken manifest")
    return 0


def main(args):
    sys.stdout.reconfigure(encoding="utf-8")
    if args == ["--break"]:
        return broken()
    out = package.OUT
    setup = out / "SnaprKaps-Setup.exe"
    expect(package.product_version(setup) == NUMBER, f"Setup.exe is version {NUMBER}")
    check_names()
    check_msix(out / "SnaprKaps.msix")
    check_refusals()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        check_running_copy(pathlib.Path(tmp))
    print(f"{len(problems)} problem(s)" if problems else "OK")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
