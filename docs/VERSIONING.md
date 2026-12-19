# Versions

A SnaprKaps build is named like this: `v0.3.0 (build 183, 0d727bb)`.

| Part | Example | Moves when | Moved by |
| --- | --- | --- | --- |
| Major | `1`.0.0 | Settings files or shortcuts people rely on stop working. Stays 0 until the first public release. | `bump major` |
| Minor | 0.`3`.0 | Something new, or something works differently (`feat:`). Before 1.0 also a break (`feat!:`). | `bump minor` |
| Patch | 0.3.`1` | Only fixes and speed (`fix:`, `perf:`). | `bump patch` |
| Build | `183` | Every commit. It is the number of commits, so a later build has a higher number. | by itself |
| Commit | `0d727bb` | Every commit. | by itself |

`modified` after the commit means the build has changes that were never committed. Never give such a
build to anyone.

Documentation, tests and chores raise only the build number.

## Where it shows

- Settings → About, and "Copy version info" there.
- The first line of every start in the log: `start 0.3.0 (build 183, 0d727bb)`.
- The exe's Properties → Details: file version `0.3.0.183`, product version `0.3.0+183.0d727bb`.

## For each change

Say what users notice under `[Unreleased]` in `CHANGELOG.md`, in the same commit.

## For each release, merge into `main`, or build for someone else

```powershell
python tools/version.py bump auto
git commit -am "chore(release): 0.3.1"
python tools/version.py check
```

`bump auto` reads the commits since the last version and picks patch or minor. It changes
`Cargo.toml`, `Cargo.lock` and the changelog together. `check` fails when a `feat:`, `fix:` or
`perf:` commit that touches the app came after the last version. `cargo test` (and so CI) fails when
`Cargo.toml` and the changelog disagree.

Build after the commit, not before, or the build is marked `modified`. Tag what was published:
`git tag v0.3.1`.

## Good to know

- The build number needs the full git history. With a shallow checkout (GitHub's default) it is left
  out; a release workflow needs `fetch-depth: 0`.
- The number counts the commits of its own branch, so compare it only between builds of one branch.
- The Microsoft Store wants 0 as the fourth number of a package: use `0.3.0.0` there.
