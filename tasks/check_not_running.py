"""SNAPR-004 DoD: fail fast when snapr.exe is running.

A running snapr locks target/release/snapr.exe (the release build fails with "Access is denied")
and holds the capture hotkey (the benchmark refuses to start). Quit it from the tray first.
"""
import subprocess
import sys

out = subprocess.run(
    ["tasklist", "/FI", "IMAGENAME eq snapr.exe", "/FO", "CSV", "/NH"],
    capture_output=True, text=True, encoding="utf-8", errors="replace",
).stdout
if "snapr.exe" in out.lower():
    print("FAIL snapr.exe is running; quit it from the tray, then run the DoD again")
    sys.exit(1)
print("OK: snapr.exe is not running")
