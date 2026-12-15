"""SNAPR-016 file gate (proves R8-R10).

R8  the owner's pick is recorded: tasks/SNAPR-016.direction.md has every contract section,
    tasks/SNAPR-016.tokens.json parses and has the keys the code will read.
R9  tasks/SNAPR-017.yaml exists and passes `tc.py validate`.
R10 nothing changed under crates/, tools/, Cargo.toml or Cargo.lock compared to the base branch.

--selftest-bad runs the same checks on a deliberately empty folder, so it must fail with "missing".
Exit 0 = all good; exit 1 = a reason line per failure.
"""
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "fix/v0.2-health"
TC = os.environ.get("TC_PY") or str(Path.home() / "Desktop" / "บทความ" / "task-contract-kit" / "adapters"
                                     / "claude-code" / "skills" / "task-contract" / "scripts" / "tc.py")
SECTIONS = ["PICK", "THESIS", "OWN-WORLD", "STORY", "FIRST VIEWPORT", "FORM", "FINISH", "GLASS RULES", "SETTINGS"]
TOKEN_KEYS = {
    "direction": str,
    "colors": dict,
    "glass": dict,
    "settings": dict,
}
GLASS_KEYS = ["fill", "solid", "blur_px", "saturate", "brightness", "sheen", "radius", "shadow", "light"]
COLOR_KEYS = ["ground", "raised", "text", "text2", "muted", "accent", "on_accent", "live"]


def check(tasks: Path, run_git: bool) -> list:
    bad = []
    d = tasks / "SNAPR-016.direction.md"
    if not d.is_file():
        bad.append("missing: SNAPR-016.direction.md")
    else:
        text = d.read_text(encoding="utf-8")
        for s in SECTIONS:
            if f"## {s}" not in text:
                bad.append(f"missing section: {s}")
    t = tasks / "SNAPR-016.tokens.json"
    if not t.is_file():
        bad.append("missing: SNAPR-016.tokens.json")
    else:
        try:
            tok = json.loads(t.read_text(encoding="utf-8"))
        except ValueError as e:
            bad.append(f"tokens.json does not parse: {e}")
            tok = {}
        for k, typ in TOKEN_KEYS.items():
            if not isinstance(tok.get(k), typ):
                bad.append(f"missing token: {k}")
        for k in GLASS_KEYS:
            if k not in (tok.get("glass") or {}):
                bad.append(f"missing token: glass.{k}")
        for k in COLOR_KEYS:
            v = (tok.get("colors") or {}).get(k)
            if not (isinstance(v, str) and v.startswith("#") and len(v) == 7):
                bad.append(f"missing token: colors.{k} as #RRGGBB")
    c = tasks / "SNAPR-017.yaml"
    if not c.is_file():
        bad.append("missing: SNAPR-017.yaml")
    else:
        r = subprocess.run([sys.executable, TC, "validate", str(c)], cwd=ROOT, capture_output=True, text=True,
                           encoding="utf-8", errors="replace")
        if r.returncode != 0:
            bad.append("SNAPR-017.yaml does not validate: " + (r.stdout + r.stderr).strip().splitlines()[-1][:200])
    if run_git:
        # compare with the fork point, not the base tip: other sessions keep committing to the base branch
        mb = subprocess.run(["git", "merge-base", "HEAD", BASE], cwd=ROOT, capture_output=True, text=True)
        fork = mb.stdout.strip() or BASE
        r = subprocess.run(["git", "diff", "--name-only", fork, "--", "crates", "tools", "Cargo.toml", "Cargo.lock"],
                           cwd=ROOT, capture_output=True, text=True)
        if r.returncode != 0:
            bad.append(f"git diff against {BASE} failed: {r.stderr.strip()[:200]}")
        elif r.stdout.strip():
            bad.append("code changed (must be none): " + ", ".join(r.stdout.split()[:5]))
    return bad


def main() -> int:
    if "--selftest-bad" in sys.argv:
        with tempfile.TemporaryDirectory() as tmp:
            bad = check(Path(tmp), run_git=False)
    else:
        bad = check(ROOT / "tasks", run_git=True)
    for b in bad:
        print("FAIL", b)
    if not bad:
        print("OK direction, tokens, SNAPR-017 contract and no code changes")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
