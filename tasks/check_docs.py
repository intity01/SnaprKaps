"""SNAPR-004 DoD (R9, R13): every number in the docs/benchmarks tables matches its JSON file.

A table is wrapped as `<!-- results: PATH -->` ... `<!-- /results -->`. A row ends with a comment
listing the keys its numbers come from, in the order they appear in the row:
  - `snapr/editor/pen_max_gap_ms`  entry named `snapr` in the file's `results` list, then the path
  - `median/old/x`                 a path from the file's root
  - `KEY#count`                    length of a list;  `KEY#over=N`  how many items are > N
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"<!-- results: (\S+) -->\n(.*?)<!-- /results -->", re.S)
ROW_KEYS = re.compile(r"<!--\s*(.*?)\s*-->")
NUM = re.compile(r"\d+(?:\.\d+)?")


def lookup(data, key):
    path, _, op = key.partition("#")
    parts = path.split("/")
    if isinstance(data.get("results"), list):
        data = next((e for e in data["results"] if e.get("name") == parts[0]), None)
        parts = parts[1:]
        if data is None:
            raise KeyError(f"no result named {path.split('/')[0]}")
    for p in parts:
        data = data[p]
    if op == "count":
        return len(data)
    if op.startswith("over="):
        return sum(1 for x in data if x > float(op[5:]))
    return data


def matches(shown, value):
    decimals = len(shown.split(".")[1]) if "." in shown else 0
    return abs(round(value, decimals) - float(shown)) < 10 ** -(decimals + 1)


errors = []
readme = (ROOT / "docs/benchmarks/README.md").read_text(encoding="utf-8")
blocks = BLOCK.findall(readme)
if not blocks:
    errors.append("docs/benchmarks/README.md has no results table")
for rel, body in blocks:
    evidence = ROOT / rel
    if not evidence.is_file():
        errors.append(f"{rel}: evidence file missing")
        continue
    data = json.loads(evidence.read_text(encoding="utf-8"))
    for line in body.splitlines():
        m = ROW_KEYS.search(line)
        if not m:
            continue
        cells = line[: m.start()]
        shown = NUM.findall(cells.split("|", 2)[2] if cells.count("|") >= 2 else cells)
        try:
            values = [lookup(data, k) for k in m.group(1).split()]
        except (KeyError, TypeError, IndexError) as e:
            errors.append(f"{rel}: {m.group(1)}: {e!r}")
            continue
        for v in values:
            if not any(matches(s, v) for s in shown):
                errors.append(f"{rel}: {m.group(1)} = {v} is not in row: {cells.strip()}")
        for s in shown:
            if not any(matches(s, v) for v in values):
                errors.append(f"{rel}: the table shows {s}, evidence has none like it: {cells.strip()}")

if errors:
    print("\n".join(errors))
    sys.exit(1)
print(f"ok: {sum(len(b.splitlines()) for _, b in blocks)} lines in {len(blocks)} tables match their evidence")
