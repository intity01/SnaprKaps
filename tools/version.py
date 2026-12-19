"""Show, raise and check the SnaprKaps version. The rules are in docs/VERSIONING.md.

  python tools/version.py show                          what a build of this commit calls itself
  python tools/version.py bump auto|patch|minor|major   raise it, and date the changelog
  python tools/version.py check                         fail when a change has no new version yet
  python tools/version.py notes                         the changelog of this version, for the release page
"""
import datetime
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CARGO, LOCK, LOG = (ROOT / n for n in ("Cargo.toml", "Cargo.lock", "CHANGELOG.md"))
VERSION = re.compile(r'(?m)^version = "(\d+)\.(\d+)\.(\d+)"$')
RELEASE = re.compile(r"(?m)^## \[(\d+\.\d+\.\d+)\] - \d{4}-\d\d-\d\d$")
SHIPPED = ("crates", "assets", "Cargo.toml", "Cargo.lock")
PATCH, MINOR, MAJOR = 1, 2, 3
NAMES = {PATCH: "patch", MINOR: "minor", MAJOR: "major"}


def git(*args):
    return subprocess.run(
        ["git", *args], cwd=ROOT, capture_output=True, text=True, encoding="utf-8", check=True
    ).stdout.strip()


def read(path):
    return path.read_bytes().decode("utf-8").replace("\r\n", "\n")


def write(path, text):
    """Keep the file's own line ends."""
    crlf = b"\r\n" in path.read_bytes()
    path.write_bytes((text.replace("\n", "\r\n") if crlf else text).encode("utf-8"))


def current():
    return tuple(int(n) for n in VERSION.search(read(CARGO)).groups())


def own_packages(lock):
    """(name, version) of the packages that are ours: only those have no `source`."""
    for block in lock.split("[[package]]")[1:]:
        if "\nsource = " not in block:
            yield re.search(r'name = "(.+?)"\nversion = "(.+?)"', block).groups()


def weight(subject, body, major):
    """How far one commit moves the version (Conventional Commits)."""
    m = re.match(r"(\w+)(\([^)]*\))?(!)?:", subject)
    if not m:
        return 0
    if m[3] or "BREAKING CHANGE" in body:
        # Before 1.0 nothing is promised yet, so a break is a minor step (SemVer, rule 4).
        return MAJOR if major else MINOR
    return {"feat": MINOR, "fix": PATCH, "perf": PATCH}.get(m[1], 0)


def unreleased():
    """Commits since the version last moved that change the app, with their weight."""
    since = git("log", "-1", "--format=%H", "-G", '^version = "', "--", "Cargo.toml")
    raw = git("log", "--no-merges", "--format=%h%x1f%s%x1f%b%x1e", f"{since}..HEAD", "--", *SHIPPED)
    found = []
    for entry in filter(None, (e.strip() for e in raw.split("\x1e"))):
        short, subject, body = (entry.split("\x1f") + [""])[:3]
        step = weight(subject, body, current()[0])
        if step:
            found.append((step, short, subject))
    return found


def show():
    number, short = git("rev-list", "--count", "HEAD"), git("rev-parse", "--short=7", "HEAD")
    print(f"{'.'.join(map(str, current()))} (build {number}, {short})")
    return 0


def check():
    version = ".".join(map(str, current()))
    problems = [
        f"Cargo.lock has {name} {v}; run `cargo check`"
        for name, v in own_packages(read(LOCK))
        if v != version
    ]
    newest = RELEASE.search(read(LOG))
    if not newest or newest[1] != version:
        problems.append(f"the newest release in CHANGELOG.md is not {version}")
    todo = unreleased()
    if todo:
        problems.append(f"{len(todo)} change(s) since {version} need `bump {NAMES[max(todo)[0]]}`:")
        problems += [f"  {short} {subject}" for _, short, subject in todo[:10]]
    print("\n".join(["FAIL", *problems]) if problems else f"OK: {version} covers every change")
    return 1 if problems else 0


def notes():
    version = re.escape(".".join(map(str, current())))
    found = re.search(rf"(?ms)^## \[{version}\][^\n]*\n(.*?)(?=^## \[|^\[[^\]]+\]: |\Z)", read(LOG))
    if not found or not found[1].strip():
        print("FAIL CHANGELOG.md says nothing about this version", file=sys.stderr)
        return 1
    print(found[1].strip())
    return 0


def bump(how):
    if how == "auto":
        todo = unreleased()
        if not todo:
            print("Nothing to release since the last version.")
            return 1
        how = NAMES[max(todo)[0]]
    major, minor, patch = current()
    old = f"{major}.{minor}.{patch}"
    new = {
        "major": f"{major + 1}.0.0",
        "minor": f"{major}.{minor + 1}.0",
        "patch": f"{major}.{minor}.{patch + 1}",
    }[how]
    log, today = read(LOG), datetime.date.today().isoformat()
    notes = re.search(r"(?ms)^## \[Unreleased\]\n(.*?)(?=^## \[)", log)
    if not notes or not notes[1].strip():
        print("CHANGELOG.md has nothing under [Unreleased]; say what changed first.")
        return 1
    write(LOG, log.replace("## [Unreleased]\n", f"## [Unreleased]\n\n## [{new}] - {today}\n", 1))
    write(CARGO, VERSION.sub(f'version = "{new}"', read(CARGO), count=1))
    lock = read(LOCK)
    for name, v in list(own_packages(lock)):
        lock = lock.replace(f'name = "{name}"\nversion = "{v}"', f'name = "{name}"\nversion = "{new}"')
    write(LOCK, lock)
    print(f"{old} -> {new}. Commit it as: chore(release): {new}")
    return 0


def main(args):
    if args == ["show"]:
        return show()
    if args == ["check"]:
        return check()
    if args == ["notes"]:
        # Not the console's code page: the text goes into a file on the release runner.
        sys.stdout.reconfigure(encoding="utf-8")
        return notes()
    if len(args) == 2 and args[0] == "bump" and args[1] in ("auto", *NAMES.values()):
        return bump(args[1])
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
