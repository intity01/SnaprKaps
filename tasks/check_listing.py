"""SNAPR-006 DoD: the Store listing fits Microsoft's limits in both languages.

Limits: learn.microsoft.com/windows/apps/publish/publish-your-app/msix/add-and-edit-store-listing-info
  --break   add a feature that is too long; the check must then fail (negative control)
"""
import pathlib
import re
import sys

sys.stdout.reconfigure(encoding="utf-8")
TEXT = (pathlib.Path(__file__).parent.parent / "docs/store-listing.md").read_text("utf-8")
LIMITS = {"Product name": 256, "Description": 10_000, "What's new in this version": 1_500, "Short description": 1_000}
bad = 0
for language in ("ไทย (th-TH)", "English (en-US)"):
    part = TEXT.split(f"## {language}\n", 1)[1].split("\n---\n", 1)[0]
    boxes = {title: body for title, body in re.findall(r"### (.+?)\n+```\n(.*?)\n```", part, re.S)}
    sizes = [(name, len(boxes[name]), most) for name, most in LIMITS.items()]
    features = boxes["Product features"].splitlines() + (["x" * 201] if "--break" in sys.argv else [])
    sizes += [("number of features", len(features), 20), ("longest feature", max(map(len, features)), 200)]
    for name, size, most in sizes:
        bad += size > most
        print(f"{'ok  ' if size <= most else 'FAIL'}  {language} {name}: {size} of {most}")
sys.exit(1 if bad else 0)
