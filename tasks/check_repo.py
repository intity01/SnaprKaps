"""SNAPR-001 DoD: standard repo files, crate layout and docs exist (R1, R2, R10)."""
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILES = [
    "README.md", "LICENSE-MIT", "LICENSE-APACHE", "CONTRIBUTING.md", "CODE_OF_CONDUCT.md",
    "SECURITY.md", "CHANGELOG.md", ".editorconfig", "rustfmt.toml", ".gitignore",
    ".github/workflows/ci.yml", ".github/pull_request_template.md", ".github/dependabot.yml",
    "docs/ARCHITECTURE.md", "docs/research/snipping-tool-gaps.md",
]
CRATES = ["snaprkaps-core", "snaprkaps-capture", "snaprkaps-overlay", "snaprkaps-clipboard", "snaprkaps-app", "snaprkaps-bench"]

errors = [f"missing file: {f}" for f in FILES if not (ROOT / f).is_file()]
if not list((ROOT / ".github/ISSUE_TEMPLATE").glob("*")):
    errors.append("missing .github/ISSUE_TEMPLATE/*")

ws = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8")) if (ROOT / "Cargo.toml").is_file() else {}
if ws.get("workspace", {}).get("package", {}).get("license") != "MIT OR Apache-2.0":
    errors.append('workspace.package.license must be "MIT OR Apache-2.0"')
members = ws.get("workspace", {}).get("members", [])
for c in CRATES:
    if not (ROOT / "crates" / c / "Cargo.toml").is_file():
        errors.append(f"missing crate: crates/{c}")
    if f"crates/{c}" not in members and "crates/*" not in members:
        errors.append(f"crate not in workspace members: crates/{c}")

core_lib = ROOT / "crates/snaprkaps-core/src/lib.rs"
if core_lib.is_file() and "#![forbid(unsafe_code)]" not in core_lib.read_text(encoding="utf-8"):
    errors.append("snaprkaps-core must declare #![forbid(unsafe_code)]")

arch = ROOT / "docs/ARCHITECTURE.md"
if arch.is_file():
    text = arch.read_text(encoding="utf-8").lower()
    for word in ("rust", "c++", "assembly", "benchmark"):
        if word not in text:
            errors.append(f"docs/ARCHITECTURE.md does not mention '{word}'")
gaps = ROOT / "docs/research/snipping-tool-gaps.md"
if gaps.is_file() and "https://" not in gaps.read_text(encoding="utf-8"):
    errors.append("docs/research/snipping-tool-gaps.md has no source links")

for e in errors:
    print("FAIL", e)
print("OK" if not errors else f"{len(errors)} problem(s)")
sys.exit(1 if errors else 0)
