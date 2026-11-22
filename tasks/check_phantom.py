"""SNAPR-002 DoD: phantom-kit is used as a git dependency pinned to a0edd06, and the local
phantom-kit folder is untouched (clean, same commit)."""

import re
import subprocess
import sys
from pathlib import Path

REV = "a0edd06038872ec76bbe8215c557727c7fd456cb"
LOCAL = Path(r"C:\Users\Intity01\Desktop\phantom-kit")
ROOT = Path(__file__).resolve().parent.parent

problems = []

manifests = [ROOT / "Cargo.toml", *ROOT.glob("crates/*/Cargo.toml")]
deps = []
for m in manifests:
    for line in m.read_text(encoding="utf-8").splitlines():
        if re.match(r"\s*phantom-kit\s*=", line):
            deps.append((m.relative_to(ROOT), line.strip()))
if not deps:
    problems.append("no phantom-kit dependency in any Cargo.toml")
for path, line in deps:
    if "path" in line:
        problems.append(f"{path}: phantom-kit must not be a path dependency: {line}")
    if "workspace = true" in line:
        continue
    if "github.com/intity01/phantom-kit" not in line or not re.search(r'rev\s*=\s*"a0edd06', line):
        problems.append(f"{path}: phantom-kit must be git + rev a0edd06: {line}")

lock = (ROOT / "Cargo.lock").read_text(encoding="utf-8")
if f"phantom-kit?rev=a0edd06" not in lock and REV not in lock:
    problems.append("Cargo.lock does not pin phantom-kit to a0edd06")

if LOCAL.exists():
    def git(*args):
        return subprocess.run(["git", "-C", str(LOCAL), *args], capture_output=True,
                              text=True, check=True).stdout.strip()
    if git("rev-parse", "HEAD") != REV:
        problems.append("local phantom-kit HEAD moved from a0edd06")
    if git("status", "--porcelain"):
        problems.append("local phantom-kit has uncommitted changes")

for p in problems:
    print("FAIL", p)
if problems:
    sys.exit(1)
print("OK")
