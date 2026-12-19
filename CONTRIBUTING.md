# Contributing to SnaprKaps

Thanks for helping. SnaprKaps's whole point is to be fast and stable, so every change is held to a
few hard rules.

## Build

You need Windows 11 x64, [Rust stable](https://rustup.rs) (MSVC toolchain) and the Visual Studio
Build Tools with the "Desktop development with C++" workload.

```powershell
cargo build --release
cargo run --release -p snaprkaps-app
```

## Before you open a pull request

These must be clean. CI runs the same commands.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

If your change touches the capture path, also run the benchmark and paste the result in the PR:

```powershell
cargo run --release -p snaprkaps-bench -- --runs 20 --scenario all
```

## Code rules

- **At most 300 lines per file.** `crates/snaprkaps-core/tests/line_limit.rs` enforces it. When a
  file gets close, split it into a folder module by responsibility.
- **One responsibility per crate.** Pure logic (geometry, DPI, selection) lives in `snaprkaps-core`,
  which forbids `unsafe` and builds on any OS. Windows calls live in the crate that owns them.
- **Every `unsafe` block gets a `// SAFETY:` comment** saying why it is sound.
- **No new dependency without a reason** in the PR description: startup time and binary size are
  features.
- **C or C++ only where a benchmark proves Rust is not enough**, and the numbers go in the PR.
- **Measure, don't guess.** A performance claim needs `snaprkaps-bench` output before and after.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `perf:`,
`refactor:`, `docs:`, `test:`, `chore:`) and keep each commit focused on one change.

The type decides the next version: `feat:` raises the minor number, `fix:` and `perf:` the patch
number. Describe what users notice under `[Unreleased]` in `CHANGELOG.md`, in the same commit.
Before a merge into `main` or a build for someone else, run `python tools/version.py check`.
See [docs/VERSIONING.md](docs/VERSIONING.md).

## License

By contributing you agree that your work is dual-licensed under MIT or Apache-2.0, as described
in the README, without any additional terms.
