"""Fail unless every named test exists in the workspace (`cargo test -- --list`).

A `cargo test <filter>` that matches no test still exits 0, so a DoD step that relies on a filter
cannot tell "passed" from "never ran". This lists the tests and checks each name appears.
Usage: python tasks/check_tests_exist.py NAME [NAME ...]   (substring match on the test path)
"""

import subprocess
import sys


def main(names: list[str]) -> int:
    if not names:
        print("usage: check_tests_exist.py NAME [NAME ...]")
        return 2
    run = subprocess.run(
        ["cargo", "test", "--workspace", "--quiet", "--", "--list", "--format", "terse"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if run.returncode != 0:
        print(run.stderr[-2000:])
        print("cargo test --list failed")
        return 1
    listed = [line.split(": test")[0] for line in run.stdout.splitlines() if line.endswith(": test")]
    missing = [n for n in names if not any(n in t for t in listed)]
    for n in names:
        print(f"{'missing' if n in missing else 'found  '} {n}")
    if missing:
        print(f"missing {len(missing)} of {len(names)} tests")
        return 1
    print(f"all {len(names)} tests found among {len(listed)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
