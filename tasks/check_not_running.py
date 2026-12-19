"""SNAPR-004 DoD: fail fast when SnaprKaps.exe is running.

A running snapr locks target/release/SnaprKaps.exe (the release build fails with "Access is denied")
and holds the capture hotkey (the benchmark refuses to start). Quit it from the tray first.
"""
import subprocess
import sys

out = subprocess.run(
    ["tasklist", "/FO", "CSV", "/NH"],
    capture_output=True, text=True, encoding="utf-8", errors="replace",
).stdout
if "snaprkaps.exe" in out.lower() or "snapr.exe" in out.lower():
    print("FAIL SnaprKaps.exe is running; quit it from the tray, then run the DoD again")
    sys.exit(1)
print("OK: SnaprKaps.exe is not running")
