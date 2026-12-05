# Decision Log — SNAPR-012

- **2026-12-05:** Snapshot Phase 3 recording work (`70f8091`) and shared Cargo dependencies (`fc3f5c4`: `rustybuzz 0.20.1`, Windows OCR + audio property features) on `feat/phase3-screen-recording` before starting parallel swarm workers so zero workers modify `Cargo.toml`/`Cargo.lock`.
- **2026-12-05:** `AudioConfig` kept `Copy` by placing optional WASAPI endpoint device IDs in `AudioDeviceSelection`, avoiding cross-worker contention in `app.rs`.
- **2026-12-05:** Upgraded `task-contract` plugin to `v0.5.0` with Spec Kit layer (`init-constitution`, `specify`, `plan`, disjoint `swarm_slices` validation) and audited/installed `INK-Q/agy-fast` v0.3.4 (`SAFE_TO_INSTALL`).
