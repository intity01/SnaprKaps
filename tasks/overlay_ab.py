"""Hotkey -> overlay: this checkout's build against an older one, measured by the same bench.

Builds snapr at --base (a commit or tag; the default is SNAPR-001, f15969b) in a temporary
worktree with its own target folder, and this checkout's snapr and snapr-bench, all with the
same toolchain. Then runs the capture bench on each in turn, alternating which goes first, for
--pairs pairs. Both run with --no-settings and --no-toast: the default hotkey, no auto-save, and
no wait for a toast between captures, which every base build understands.

Pass (--assert): over the pairs, the median of
  key_to_visible_median_ms   (hotkey -> overlay window visible, outside view)
is at most the base's + 0.3 ms, and the median of
  internal_overlay_median_ms (snapr's own trace: hotkey -> first overlay frame composited)
is at most the base's + 0.3 ms (owner, 2026-11-24). SNAPR-003 R12 runs it against
snapr-004-done and also needs the bar in every first frame of this build.
Moves the real mouse and keyboard (the bench's synthetic hotkey and drags). snapr.exe must not
be running. Writes --out (default tasks/SNAPR-004.evidence/overlay-ab.json).
"""
import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_OLD = "f15969b"
TOOLCHAIN = "+1.100.0"
DEFAULT_OUT = ROOT / "tasks" / "SNAPR-004.evidence" / "overlay-ab.json"
KEYS = ("key_to_visible_median_ms", "internal_overlay_median_ms")


def run(cmd, cwd, env=None):
    print("$", " ".join(str(c) for c in cmd), flush=True)
    r = subprocess.run(cmd, cwd=cwd, env=env)
    if r.returncode != 0:
        sys.exit(f"FAIL: {cmd[0]} exited with {r.returncode}")


def snapr_running():
    out = subprocess.run(
        ["tasklist", "/FO", "CSV", "/NH"],
        capture_output=True, text=True, encoding="utf-8", errors="replace",
    ).stdout
    low = out.lower()
    return "snaprkaps.exe" in low or "snapr.exe" in low


def _parse_worktrees(root: Path) -> list[tuple[Path, bool]]:
    out = subprocess.run(
        ["git", "worktree", "list", "--porcelain"],
        cwd=root,
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    ).stdout
    entries: list[tuple[Path, bool]] = []
    for block in out.strip().split("\n\n"):
        if not block.strip():
            continue
        wt_path = None
        prunable = False
        for line in block.splitlines():
            if line.startswith("worktree "):
                wt_path = Path(line[len("worktree "):])
            elif line == "prunable" or line.startswith("prunable "):
                prunable = True
        if wt_path is not None:
            entries.append((wt_path, prunable))
    return entries


def _same_path(a: Path, b: Path) -> bool:
    return os.path.normcase(os.path.realpath(str(a))) == os.path.normcase(os.path.realpath(str(b)))


def build_old(work: Path, rev: str) -> Path:
    tree, target = work / "old", work / "old-target"
    ready = False
    if (tree / ".git").exists():
        head = subprocess.run(
            ["git", "rev-parse", "--verify", "HEAD"],
            cwd=tree,
            capture_output=True,
            text=True,
            encoding="utf-8",
        )
        want = subprocess.run(
            ["git", "rev-parse", "--verify", f"{rev}^{{commit}}"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
        )
        ready = (
            head.returncode == 0
            and want.returncode == 0
            and head.stdout.strip() == want.stdout.strip()
        )
    if not ready:
        entries = _parse_worktrees(ROOT)
        mine = [is_prunable for p, is_prunable in entries if _same_path(p, tree)]
        other_prunable = [
            p for p, is_prunable in entries if is_prunable and not _same_path(p, tree)
        ]
        if tree.exists() and not (tree / ".git").exists():
            shutil.rmtree(tree)
        if mine:
            if mine[0] or not tree.exists():
                if other_prunable:
                    sys.exit(
                        f"FAIL: stale {tree} needs git worktree prune, but other prunable worktree(s) exist: {other_prunable}; clean manually without touching .claude/worktrees/*"
                    )
                run(["git", "worktree", "prune"], ROOT)
            else:
                run(["git", "worktree", "remove", "--force", str(tree)], ROOT)
        run(["git", "worktree", "add", "--detach", str(tree), rev], ROOT)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    run(["cargo", TOOLCHAIN, "build", "--release", "-p", "snapr-app"], tree, env)
    return target / "release" / "snapr.exe"


def bench(bench_exe: Path, app: Path, runs: int, out: Path, use_settings: bool) -> dict:
    cmd = [bench_exe, "--runs", str(runs), "--target", "snapr", "--scenario", "capture"]
    if not use_settings:
        cmd.append("--no-settings")
    cmd += ["--no-toast", "--app", app, "--json", out]
    run(cmd, ROOT)
    data = json.loads(out.read_text(encoding="utf-8"))
    r = next(x for x in data["results"] if x["name"] in ("snaprkaps", "snapr"))
    if r["failures"]:
        sys.exit(f"FAIL: {r['failures']} failed runs for {app}")
    out_row = {k: r[k] for k in KEYS}
    if "bar_in_first_frame" in r:
        out_row["bar_in_first_frame"] = r["bar_in_first_frame"]
    return out_row


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", default=DEFAULT_OLD, help="git ref for baseline snapr build")
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT, help="output JSON path")
    ap.add_argument("--pairs", type=int, default=5)
    ap.add_argument("--runs", type=int, default=20, help="captures per bench run")
    ap.add_argument("--assert", dest="check", action="store_true")
    a = ap.parse_args()
    if snapr_running():
        sys.exit("FAIL: SnaprKaps.exe (or snapr.exe) is running; quit it from the tray first")
    work = Path(tempfile.gettempdir()) / "snapr-overlay-ab"
    work.mkdir(exist_ok=True)
    old_app = build_old(work, a.base)
    run(["cargo", TOOLCHAIN, "build", "--release", "-p", "snaprkaps-app", "-p", "snaprkaps-bench"], ROOT)
    new_app = ROOT / "target" / "release" / "SnaprKaps.exe"
    bench_exe = ROOT / "target" / "release" / "snaprkaps-bench.exe"
    pairs = []
    for i in range(a.pairs):
        order = [("old", old_app), ("new", new_app)]
        if i % 2:
            order.reverse()
        pair = {}
        for name, app in order:
            pair[name] = bench(
                bench_exe, app, a.runs, work / f"{name}-{i}.json", a.base != "f15969b"
            )
        pairs.append(pair)
        print(f"pair {i + 1}: {pair}", flush=True)
    med = {
        side: {k: statistics.median(p[side][k] for p in pairs) for k in KEYS}
        for side in ("old", "new")
    }
    visible_ok = med["new"][KEYS[0]] <= med["old"][KEYS[0]] + 0.3
    composited_ok = med["new"][KEYS[1]] <= med["old"][KEYS[1]] + 0.3
    bar_ok = all(p["new"].get("bar_in_first_frame", False) for p in pairs)
    result = {
        "old": a.base,
        "pairs": pairs,
        "median": med,
        "visible_ok": visible_ok,
        "composited_ok": composited_ok,
        "bar_in_first_frame": bar_ok,
    }
    a.out.parent.mkdir(parents=True, exist_ok=True)
    a.out.write_text(json.dumps(result, indent=2), encoding="utf-8")
    for k in KEYS:
        print(f"{k}: {a.base} {med['old'][k]:.3f} ms, now {med['new'][k]:.3f} ms")
    print(f"visible within +0.3 ms: {visible_ok}; composited within +0.3 ms: {composited_ok}; bar_in_first_frame: {bar_ok}")
    if a.check and not (visible_ok and composited_ok and bar_ok):
        sys.exit("FAIL")
    print("OK" if (visible_ok and composited_ok and bar_ok) else "done (not asserted)")


if __name__ == "__main__":
    main()
