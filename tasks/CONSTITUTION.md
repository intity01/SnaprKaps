# Project Constitution — SnaprKaps

Permanent project-wide rules and guardrails. Reference this file from task contracts via `spec.constitution`.

## Principles

- Speed and responsiveness come first on Windows 11; never add background polling, UI animations that blink, or allocations on the hot capture path without justification.
- Reliability and explicit failure handling over silent fallbacks: never use `unwrap()` or `panic!()` outside tests (`expect("why")` is allowed only for proven invariants).
- Every Rust source file in `crates/` and `tools/` stays at or under 300 lines (`crates/snaprkaps-core/tests/line_limit.rs`), split cleanly into single-purpose submodules.
- Quiet craft UI: no AI slop (no pulsing dots, glowing gradients, emoji labels, or unnecessary chrome).

## Architecture Guardrails

- Pure logic crates (`snaprkaps-core`, `snaprkaps-annotate`, `snaprkaps-settings`) MUST declare `#![forbid(unsafe_code)]` with zero OS dependencies.
- Every `unsafe` block in Windows integration crates MUST carry a `// SAFETY:` comment explaining why soundness invariants hold (`clippy::undocumented_unsafe_blocks`).
- Keep authoritative capture/editor/recording crates modular: disjoint crate boundaries enable parallel work without shared-file lockstep.
- Never alter frozen benchmark evidence tables in `README.md` without regenerating matching JSON evidence (`tasks/check_docs.py`).

## Security / Privacy

- **100% Offline Guarantee:** `SnaprKaps.exe` must ship with zero networking crates or Windows networking features, verified on every change by `python tasks/check_offline.py`.
- Zero telemetry, zero cloud uploads, and disk writes strictly limited to `%APPDATA%\SnaprKaps\settings.toml`, user-chosen exports/recordings, and Windows startup registration when opted in.
- Never inspect or log arbitrary clipboard contents or user screen pixels outside explicit user-triggered capture/export actions.

## Performance Budgets

- Hotkey-to-overlay latency, release-to-clipboard copy latency, and idle working-set targets measured by `snaprkaps-bench` and `README.md` must not regress.
- Never load Media Foundation or start the egui editor thread during background startup; initialize heavy subsystems lazily on demand.

## Verification Rules

- Minimum DoD: `python tasks/check_not_running.py`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --workspace --release`, `python tasks/check_offline.py`, `python tasks/check_repo.py`, `python tasks/check_phantom.py`, and `python tasks/check_docs.py`.
- Automated checks MUST include at least one working negative control (`check_offline.py` on a synthetic tree) before trusting the gate.
- Multi-feature and closure contracts require a blind independent verifier reading only contract, constitution, diff, and saved evidence (`VERDICT: ACCEPT`).
- Never launch `SnaprKaps.exe` from an agent shell (`exebox-*` desktop isolation), and never kill user-running processes without explicit approval.
