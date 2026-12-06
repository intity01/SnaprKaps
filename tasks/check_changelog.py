"""SNAPR-013 R4: CHANGELOG must document v0.2 (Unreleased or [0.2.x]) with the required topics."""
import argparse
import re
import sys

REQUIRED = ["library hub", "fade", "icon-first", "wallpaper"]


def v02_section(text):
    """Return the text of the [Unreleased] section plus any [0.2.x] section."""
    parts = re.split(r"(?m)^## ", text)
    keep = [p for p in parts if re.match(r"\[(Unreleased|0\.2\.\d+[^\]]*)\]", p)]
    return "\n".join(keep)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--file", default="CHANGELOG.md")
    args = ap.parse_args()
    with open(args.file, encoding="utf-8") as f:
        section = v02_section(f.read()).lower()
    missing = [t for t in REQUIRED if t not in section]
    if missing:
        print("FAIL: v0.2 section missing topics: " + ", ".join(missing))
        return 1
    print("OK: v0.2 section covers " + ", ".join(REQUIRED))
    return 0


if __name__ == "__main__":
    sys.exit(main())
