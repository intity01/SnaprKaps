"""Collect the licences of every crate that ends up inside SnaprKaps.exe into one text file.

Used by tools/package.py; run it alone to look at the result:
  python tools/third_party.py [file]
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
APP = "snaprkaps-app"
TARGET = "x86_64-pc-windows-msvc"
NAMES = ("license", "licence", "copying", "notice", "copyright", "unlicense")


def linked_crates():
    """The packages reached from the app through normal dependencies: no build or test crates."""
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET],
        cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True).stdout)
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo = [i for i, p in packages.items() if p["name"] == APP]
    seen = set()
    while todo:
        crate = todo.pop()
        if crate in seen:
            continue
        seen.add(crate)
        todo += [d["pkg"] for d in nodes[crate]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    found = [packages[i] for i in seen if packages[i]["source"]]
    return sorted(found, key=lambda p: (p["name"], p["version"]))


def texts(package):
    """Licence files of one crate, and those next to the fonts it carries."""
    folder = pathlib.Path(package["manifest_path"]).parent
    files = [f for f in folder.iterdir() if f.is_file() and f.name.lower().startswith(NAMES)]
    for fonts in folder.glob("fonts"):
        files += [f for f in fonts.iterdir() if f.suffix == ".txt"]
    for f in sorted(files):
        yield f.name, "\n".join(line.rstrip() for line in f.read_text("utf-8", "replace").splitlines()).strip()


def notices():
    crates = linked_crates()
    users = {}
    for p in crates:
        for name, text in texts(p):
            users.setdefault(text, []).append(f"{p['name']} {p['version']} ({name})")
    bare = [p for p in crates if not any(True for _ in texts(p))]
    out = ["SnaprKaps contains these open source parts. Their licences follow the list.", ""]
    out += [f"{p['name']} {p['version']}: {p['license'] or 'see below'}  {p['repository'] or ''}".rstrip()
            for p in crates]
    out += ["", "These come without a licence file of their own; the standard MIT and Apache-2.0 texts are in",
            "LICENSE-MIT.txt and LICENSE-APACHE.txt next to this file, with these copyright holders:"]
    out += [f"{p['name']} {p['version']}: {', '.join(a.split(' <')[0] for a in p['authors']) or p['repository']}" for p in bare]
    for text, names in users.items():
        out += ["", "=" * 80, *names, "-" * 80, text]
    return "\n".join(out) + "\n", crates, bare


def main(args):
    text, crates, bare = notices()
    if args:
        pathlib.Path(args[0]).write_text(text, encoding="utf-8", newline="\r\n")
    print(f"{len(crates)} crates, {len(text) // 1024} KB; without a licence file of their own: {', '.join(p['name'] for p in bare) or 'none'}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
