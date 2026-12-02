"""SNAPR-009 R2-R7 on the real desktop: the four Windows capture keys with the box ticked and
not ticked.

Sends real key events, so: do not touch the keyboard or mouse while it runs. A capture key is
sent only while this script's own full-screen test window is in front; Esc is sent only to
snapr's overlay or to Windows' screen clipping that a check itself opened. Uses temporary
settings files and a temporary save folder; the user's settings are not read.
Writes --out (JSON) and exits 1 when a check fails.
"""
import argparse
import ctypes as c
import json
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes as w
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "target" / "release" / "SnaprKaps.exe"
GREEN = (0x20, 0x80, 0x40)
LATENCY_RUNS, MAX_OVERLAY_MS = 20, 50.0
MAX_IDLE_MB, MAX_PRIVATE_MB = 15.0, 135.0
LWIN, LSHIFT, LALT, CTRL, ESC, SNAPSHOT = 0x5B, 0xA0, 0xA4, 0xA2, 0x1B, 0x2C
CLIPPING = "screenclippinghost.exe"

u, k = c.WinDLL("user32", use_last_error=True), c.WinDLL("kernel32", use_last_error=True)
psapi = c.WinDLL("psapi")
u.SetProcessDpiAwarenessContext(c.c_void_p(-4))
u.GetForegroundWindow.restype = u.FindWindowW.restype = w.HWND
u.WindowFromPoint.restype = w.HWND
u.WindowFromPoint.argtypes = [w.POINT]
u.GetClipboardData.restype = c.c_void_p
u.GetClipboardOwner.restype = w.HWND
k.OpenProcess.restype = w.HANDLE
k.GlobalLock.restype = c.c_void_p
k.GlobalLock.argtypes = k.GlobalUnlock.argtypes = [c.c_void_p]
k.GlobalSize.restype = c.c_size_t
k.GlobalSize.argtypes = [c.c_void_p]

TARGET = r"""
import ctypes, sys, tkinter as tk
ctypes.windll.user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
r = tk.Tk(); r.title(sys.argv[1]); r.configure(bg='#208040', cursor='none')
r.attributes('-fullscreen', True); r.attributes('-topmost', True)
log = open(sys.argv[2], 'a')
r.bind('<KeyPress>', lambda e: (log.write(str(e.keycode) + '\n'), log.flush()))
r.after(200, r.focus_force); r.after(600000, r.destroy); r.mainloop()
"""
TITLE = "snapr keys test window"


class MI(c.Structure):
    _fields_ = [("dx", w.LONG), ("dy", w.LONG), ("data", w.DWORD), ("flags", w.DWORD),
                ("time", w.DWORD), ("extra", c.c_size_t)]


class KI(c.Structure):
    _fields_ = [("vk", w.WORD), ("scan", w.WORD), ("flags", w.DWORD), ("time", w.DWORD),
                ("extra", c.c_size_t)]


class U(c.Union):
    _fields_ = [("mi", MI), ("ki", KI)]


class INPUT(c.Structure):
    _fields_ = [("type", w.DWORD), ("u", U)]


class Memory(c.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [
        (n, c.c_size_t) for n in ("peak_ws", "ws", "qpp", "qp", "qnpp", "qnp", "private",
                                  "peak_private")]


def key(vk, up=False):
    ext = 1 if vk in (LWIN, SNAPSHOT) else 0
    return INPUT(1, U(ki=KI(vk, u.MapVirtualKeyW(vk, 0), ext | (2 if up else 0), 0, 0)))


def send(*items):
    arr = (INPUT * len(items))(*items)
    if u.SendInput(len(items), arr, c.sizeof(INPUT)) != len(items):
        raise SystemExit("BLOCKED: Windows refused the input (is an elevated window in front?)")


def chord(*vks):
    send(*[key(v) for v in vks], *[key(v, True) for v in reversed(vks)])


def front():
    """(process id, executable name) of the window in front."""
    h = u.GetForegroundWindow()
    pid = w.DWORD()
    u.GetWindowThreadProcessId(h, c.byref(pid))
    name, p = "?", k.OpenProcess(0x1000, False, pid.value)
    if p:
        buf, n = c.create_unicode_buffer(512), w.DWORD(512)
        if k.QueryFullProcessImageNameW(p, 0, buf, c.byref(n)):
            name = Path(buf.value).name.lower()
        k.CloseHandle(p)
    return pid.value, name


def overlay_visible():
    h = u.FindWindowW("SnaprKaps.overlay", None)
    return bool(h and u.IsWindowVisible(h))


def overlay_has_keyboard():
    h = u.FindWindowW("SnaprKaps.overlay", None)
    return bool(h and u.GetForegroundWindow() == h)


def wait(condition, seconds=3.0):
    end = time.perf_counter() + seconds
    while time.perf_counter() < end:
        if condition():
            return True
        time.sleep(0.001)
    return False


class Desk:
    """The test window, and the rule that keys are only sent while it is in front."""

    def __init__(self, work):
        self.keys_log = work / "keys.log"
        self.keys_log.write_text("")
        script = work / "target.py"
        script.write_text(TARGET, encoding="utf-8")
        self.window = subprocess.Popen([sys.executable, str(script), TITLE, str(self.keys_log)])
        time.sleep(2.0)

    def ready(self):
        for _ in range(5):
            if front()[0] == self.window.pid:
                time.sleep(0.2)
                return
            u.SetForegroundWindow(u.FindWindowW(None, TITLE))
            time.sleep(0.3)
            if front()[0] != self.window.pid:
                self.click_into()
            time.sleep(0.3)
        raise SystemExit(f"stopped: the test window is not in front ({front()[1]} is)")

    def click_into(self):
        """Windows may refuse the focus change; a click gives it, and is sent only when the
        window under the point is the test window itself."""
        x, y = u.GetSystemMetrics(0) // 2, u.GetSystemMetrics(1) // 2
        u.SetCursorPos(x, y)
        pid = w.DWORD()
        u.GetWindowThreadProcessId(u.WindowFromPoint(w.POINT(x, y)), c.byref(pid))
        if pid.value == self.window.pid:
            send(INPUT(0, U(mi=MI(flags=0x0002))), INPUT(0, U(mi=MI(flags=0x0004))))

    def press(self, *vks):
        self.ready()
        chord(*vks)

    def close_overlay(self):
        """Esc on the focused bar; `False` when that did not close it (it is then closed by
        message, and the run stops if even that fails: later checks would mean nothing)."""
        closed = True
        if overlay_visible():
            if overlay_has_keyboard():
                chord(ESC)
            closed = wait(lambda: not overlay_visible())
            if not closed:
                h = u.FindWindowW("SnaprKaps.overlay", None)
                u.PostMessageW(h, 0x0100, ESC, 0)
                u.PostMessageW(h, 0x0100, ESC, 0)
                if not wait(lambda: not overlay_visible()):
                    raise SystemExit("stopped: snapr's capture bar would not close")
        time.sleep(0.4)
        return closed

    def windows_clipping_appears(self, seconds=3.0):
        """Whether Windows' screen clipping came to the front; closes it if it did."""
        came = wait(lambda: front()[1] == CLIPPING, seconds)
        if came:
            time.sleep(0.5)
            if front()[1] == CLIPPING:
                chord(ESC)
            time.sleep(0.8)
        return came


def clipboard():
    """(width, height, colour of the middle pixel) of the picture on the clipboard."""
    for _ in range(40):
        if u.OpenClipboard(None):
            break
        time.sleep(0.05)
    try:
        h = u.GetClipboardData(8)
        if not h:
            return None
        p = k.GlobalLock(h)
        raw = c.string_at(p, k.GlobalSize(h))
        k.GlobalUnlock(h)
    finally:
        u.CloseClipboard()
    header = int.from_bytes(raw[0:4], "little")
    width = int.from_bytes(raw[4:8], "little", signed=True)
    height = abs(int.from_bytes(raw[8:12], "little", signed=True))
    bits = int.from_bytes(raw[14:16], "little")
    masks = 12 if int.from_bytes(raw[16:20], "little") == 3 and header == 40 else 0
    stride = (width * bits + 31) // 32 * 4
    at = header + masks + stride * (height // 2) + bits // 8 * (width // 2)
    return width, height, (raw[at + 2], raw[at + 1], raw[at])


def copied_by(process):
    """Whether the clipboard's owner is `process`: Windows' own PrintScreen keys also fill the
    clipboard with this test window, so the picture alone proves nothing."""
    pid = w.DWORD()
    u.GetWindowThreadProcessId(u.GetClipboardOwner(), c.byref(pid))
    return pid.value == process.pid


def modifiers_down():
    return [hex(v) for v in (0x10, 0x11, 0x12, LWIN, 0x5C, SNAPSHOT, 0x53)
            if u.GetAsyncKeyState(v) & 0x8000]


def copied_after(action, seconds=4.0):
    before = u.GetClipboardSequenceNumber()
    action()
    if not wait(lambda: u.GetClipboardSequenceNumber() != before, seconds):
        return None
    time.sleep(0.15)
    return clipboard()


def screenshots():
    homes = [os.environ.get("USERPROFILE"), os.environ.get("OneDrive")]
    return {p for home in homes if home
            for p in (Path(home) / "Pictures" / "Screenshots").glob("*.png")}


def memory_mb(process):
    m = Memory(cb=c.sizeof(Memory))
    psapi.GetProcessMemoryInfo(w.HANDLE(int(process._handle)), c.byref(m), m.cb)
    return m.ws / 2**20, m.private / 2**20


class Report:
    def __init__(self):
        self.checks = []

    def check(self, name, ok, detail=""):
        self.checks.append({"check": name, "ok": bool(ok), "detail": str(detail)})
        print(f"{'PASS' if ok else 'FAIL'} {name}" + (f"  [{detail}]" if detail else ""),
              flush=True)


def start(work, name, text):
    settings = work / f"{name}.toml"
    settings.write_text(text, encoding="utf-8")
    process = subprocess.Popen([str(APP), "--settings", str(settings),
                                "--trace", str(work / f"{name}.jsonl")])
    time.sleep(2.5)
    if process.poll() is not None:
        raise SystemExit("snapr exited at start (is another snapr running?)")
    return process


def stop(process):
    h = u.FindWindowW("SnaprKaps.main", None)
    if h:
        u.PostMessageW(h, 0x0010, 0, 0)
    try:
        process.wait(5)
    except subprocess.TimeoutExpired:
        process.kill()
    time.sleep(0.5)


def full_screen(picture, size):
    return picture is not None and picture[:2] == size and all(
        abs(a - b) <= 6 for a, b in zip(picture[2], GREEN))


def with_the_box_ticked(desk, report, work, size):
    folder = work / "saved"
    path = str(folder).replace("\\", "\\\\")
    snapr = start(work, "on", f'replace_windows_keys = true\nautosave_folder = "{path}"\n')
    try:
        time.sleep(2.0)
        ws, private = memory_mb(snapr)
        report.check("idle working set with the keys taken", ws <= MAX_IDLE_MB, f"{ws:.2f} MB")
        report.check("idle private bytes with the keys taken", private <= MAX_PRIVATE_MB,
                     f"{private:.1f} MB")
        for name, vks in [("Win+Shift+S", (LWIN, LSHIFT, 0x53)), ("PrintScreen", (SNAPSHOT,)),
                          ("Ctrl+Alt+S (snapr's own)", (CTRL, LALT, 0x53))]:
            desk.press(*vks)
            shown = wait(overlay_visible)
            time.sleep(0.8)
            who = front()[1]
            report.check(f"{name} opens snapr's capture bar", shown, who)
            report.check(f"{name}: the bar has the keyboard", overlay_has_keyboard(), who)
            report.check(f"{name}: Windows' screen clipping did not open", who != CLIPPING, who)
            report.check(f"{name}: Esc closes the bar", desk.close_overlay())
        times, stuck = [], 0
        for _ in range(LATENCY_RUNS):
            desk.ready()
            if overlay_visible():
                raise SystemExit("stopped: the bar did not close before a timing run")
            began = time.perf_counter()
            chord(SNAPSHOT)
            if wait(overlay_visible):
                times.append((time.perf_counter() - began) * 1000)
            time.sleep(0.3)
            stuck += not desk.close_overlay()
        report.check("Esc closed the bar after every timing run", stuck == 0, f"{stuck} stuck")
        median = statistics.median(times) if times else None
        report.check("PrintScreen to overlay on screen, median of runs",
                     len(times) == LATENCY_RUNS and median <= MAX_OVERLAY_MS,
                     f"{median and round(median, 2)} ms, {len(times)}/{LATENCY_RUNS} runs")
        picture = copied_after(lambda: desk.press(LALT, SNAPSHOT))
        report.check("Alt+PrintScreen copies the window in front", full_screen(picture, size),
                     picture)
        report.check("Alt+PrintScreen: snapr filled the clipboard", copied_by(snapr))
        time.sleep(0.8)
        report.check("Alt+PrintScreen leaves the window in front", front()[0] == desk.window.pid,
                     front()[1])
        before = screenshots()
        picture = copied_after(lambda: desk.press(LWIN, SNAPSHOT))
        report.check("Win+PrintScreen copies every screen", picture and picture[:2] == size, picture)
        report.check("Win+PrintScreen: snapr filled the clipboard", copied_by(snapr))
        saved = wait(lambda: list(folder.glob("*.png")), 5.0)
        report.check("Win+PrintScreen saves a file with auto-save off", saved,
                     [p.name for p in folder.glob("*.png")])
        time.sleep(1.5)
        report.check("Windows saved no screenshot of its own", screenshots() == before,
                     sorted(p.name for p in screenshots() - before))
        report.check("no Start menu, search or screen clipping after the PrintScreen keys",
                     front()[0] == desk.window.pid, front()[1])
        desk.keys_log.write_text("")
        desk.press(0x41)
        time.sleep(0.5)
        got = desk.keys_log.read_text().split()
        # Virtual-key codes, so the check holds on a Thai keyboard layout too.
        report.check("an ordinary key reaches the window in front", got == [str(0x41)], got)
        report.check("no key is left down", not modifiers_down(), modifiers_down())
        report.check("snapr is still running", snapr.poll() is None)
    finally:
        stop(snapr)
    desk.press(LWIN, LSHIFT, 0x53)
    came = desk.windows_clipping_appears()
    report.check("after snapr quits, Win+Shift+S is Windows' again", came)


def with_an_own_shortcut(desk, report, work, size):
    snapr = start(work, "own",
                  'replace_windows_keys = true\nhotkey_fullscreen = "PrintScreen"\n')
    try:
        picture = copied_after(lambda: desk.press(SNAPSHOT))
        report.check("PrintScreen set as full-screen shortcut still captures the screen",
                     picture and picture[:2] == size and copied_by(snapr), picture)
        report.check("own PrintScreen does not open the capture bar",
                     not wait(overlay_visible, 1.0))
        desk.close_overlay()
        desk.press(LWIN, LSHIFT, 0x53)
        report.check("with own PrintScreen, Win+Shift+S still opens the bar",
                     wait(overlay_visible))
        time.sleep(0.8)
        desk.close_overlay()
    finally:
        stop(snapr)
        desk.windows_clipping_appears(0.5)


def with_the_box_clear(desk, report, work):
    snapr = start(work, "off", "replace_windows_keys = false\n")
    try:
        desk.press(LWIN, LSHIFT, 0x53)
        came = desk.windows_clipping_appears()
        report.check("box clear: Win+Shift+S opens Windows' clipping, not snapr",
                     came and not overlay_visible())
        desk.press(SNAPSHOT)
        shown = wait(overlay_visible, 1.5)
        report.check("box clear: PrintScreen does not open snapr", not shown)
        desk.close_overlay()
    finally:
        stop(snapr)
        # That PrintScreen is Windows' own: close what it opened.
        desk.windows_clipping_appears(0.5)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--out", required=True)
    out = Path(args.parse_args().out)
    if u.FindWindowW("SnaprKaps.main", None):
        raise SystemExit("snapr is already running; quit it from the tray first")
    if not APP.is_file():
        raise SystemExit(f"build snapr first: {APP} is missing")
    work = Path(tempfile.mkdtemp(prefix="snapr-keys-"))
    report = Report()
    size = (u.GetSystemMetrics(78), u.GetSystemMetrics(79))
    desk = Desk(work)
    try:
        with_the_box_ticked(desk, report, work, size)
        with_an_own_shortcut(desk, report, work, size)
        with_the_box_clear(desk, report, work)
    finally:
        desk.window.kill()
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(report.checks, indent=2), encoding="utf-8")
        shutil.rmtree(work, ignore_errors=True)
    failed = sum(not x["ok"] for x in report.checks)
    print(f"{len(report.checks) - failed} passed, {failed} failed")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
