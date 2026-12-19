"""SNAPR-003 DoD (R13): verify snaprkaps-app has no networking crates or Windows network features."""
import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

FORBIDDEN_CRATES = (
    "reqwest",
    "ureq",
    "hyper",
    "hyper-util",
    "tokio",
    "mio",
    "socket2",
    "rustls",
    "native-tls",
    "openssl",
    "curl",
    "attohttpc",
    "minreq",
    "surf",
    "isahc",
    "h2",
    "h3",
    "quinn",
    "tonic",
    "tungstenite",
    "async-net",
    "smol",
    "wininet",
    "winhttp",
)

FORBIDDEN_WIN_FEATURES = (
    "Networking",
    "Win32_Networking",
    "Win32_NetworkManagement",
    "Win32_Web",
    "Web_Http",
)


def check_tree(tree_text: str) -> list[str]:
    hits: list[str] = []
    for crate in FORBIDDEN_CRATES:
        rx = re.compile(rf"(?:^|[├└│─\s]){re.escape(crate)}\s+v\d+", re.M)
        if rx.search(tree_text):
            hits.append(f"forbidden network crate in dependency tree: {crate}")
    return hits


def check_manifests() -> list[str]:
    hits: list[str] = []
    manifests = [ROOT / "Cargo.toml", *sorted((ROOT / "crates").glob("*/Cargo.toml"))]
    for mf in manifests:
        text = mf.read_text(encoding="utf-8")
        for feat in FORBIDDEN_WIN_FEATURES:
            if re.search(rf'"{re.escape(feat)}(?:_[^"]*)?"', text):
                rel = mf.relative_to(ROOT).as_posix()
                hits.append(f"forbidden Windows network feature in {rel}: {feat}")
    return hits


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tree-file", help="Check a saved `cargo tree` output file instead of running cargo tree.")
    args = ap.parse_args()

    errors: list[str] = []
    if args.tree_file:
        tree_text = Path(args.tree_file).read_text(encoding="utf-8")
        errors.extend(check_tree(tree_text))
    else:
        r = subprocess.run(
            ["cargo", "tree", "-p", "snaprkaps-app"],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
            errors="replace",
        )
        if r.returncode != 0:
            print(f"FAIL: cargo tree exited with {r.returncode}: {r.stderr.strip()}")
            return 1
        errors.extend(check_tree(r.stdout))
        errors.extend(check_manifests())

    if errors:
        for e in errors:
            print(f"FAIL: {e}")
        return 1
    print("OK: snaprkaps-app dependency tree has no network crates or Windows networking features")
    return 0


if __name__ == "__main__":
    sys.exit(main())
