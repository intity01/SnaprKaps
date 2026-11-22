"""SNAPR-001 DoD: GitHub repo is private and CI passed on the local HEAD commit (R11)."""
import json
import subprocess
import sys


def run(*args: str) -> str:
    return subprocess.run(args, capture_output=True, text=True, check=True, encoding="utf-8").stdout.strip()


try:
    head = run("git", "rev-parse", "HEAD")
    repo = json.loads(run("gh", "repo", "view", "--json", "nameWithOwner,visibility"))
    runs = json.loads(run("gh", "run", "list", "--commit", head, "--json", "name,status,conclusion"))
except (subprocess.CalledProcessError, FileNotFoundError) as e:
    print("FAIL", e)
    sys.exit(1)

errors = []
if repo.get("visibility") != "PRIVATE":
    errors.append(f"repo {repo.get('nameWithOwner')} is {repo.get('visibility')}, expected PRIVATE")
if not runs:
    errors.append(f"no CI run for HEAD {head[:10]}")
for r in runs:
    if r["status"] != "completed" or r["conclusion"] != "success":
        errors.append(f"CI '{r['name']}': {r['status']}/{r['conclusion']}")

for e in errors:
    print("FAIL", e)
print(f"OK: {repo.get('nameWithOwner')} HEAD {head[:10]} CI green" if not errors else f"{len(errors)} problem(s)")
sys.exit(1 if errors else 0)
