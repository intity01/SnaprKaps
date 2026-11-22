# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Cargo workspace split by responsibility: `snapr-core`, `snapr-capture`, `snapr-overlay`,
  `snapr-clipboard`, `snapr-app`, `snapr-bench`.
- Region capture: global hotkey, full-screen overlay across monitors with different DPI,
  drag to select, image copied to the clipboard on mouse release.
- `snapr-bench`, which measures hotkey-to-overlay and release-to-clipboard latency for snapr
  and for the Windows Snipping Tool with the same method.
- A test that keeps every Rust file at or under 300 lines.
