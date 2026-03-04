# CH34X

Cross-platform CH34X (CH340/CH341 family) installer and diagnostics toolkit built in Rust.

This repository focuses on a clean, testable architecture for installation workflows, device detection, and post-install validation across Linux, Windows, and macOS.

## Goals

- Provide a structured installer and diagnostics workflow for CH34X boards.
- Keep code maintainable with clean boundaries between domain logic and OS adapters.
- Enable predictable quality gates with unit, integration, and end-to-end tests.

## Repository Structure

- `crates/ch34x-core`: domain models, contracts, support matrix, shared error types.
- `crates/ch34x-installer`: installer/validation CLI and OS-specific adapters.
- `crates/ch34x-doctor`: diagnostics CLI with machine-readable report output.
- `docs/`: installation and troubleshooting documentation.

## Support Baseline

- Windows 10/11
- macOS 10.13+
- Ubuntu 18.04+ and Debian 10+

See `docs/SUPPORT_MATRIX.md` for compatibility levels and scope.

## Current Status (March 2026)

This repository is at a strong MVP stage and suitable for active development and internal validation.

- `Done`: multi-OS CLI flows (`detect`, `bootstrap`, `fix`, `install`, `validate`), schema-versioned JSON reports, health scoring, Linux sysfs detection, and automated tests.
- `In progress`: deeper platform-native installation automation and richer OS-specific integration checks.
- `Pending for production-grade distribution`: signed packaging and release pipelines for Windows/macOS/Linux.

### Delivery Readiness Snapshot

- Developer readiness: `Ready`
- Linux validation readiness: `Ready`
- End-user zero-friction installer readiness: `Not yet`

## Quick Start

```bash
source "$HOME/.cargo/env"
cargo build --workspace
cargo test --workspace
```

## CLI Usage

Installer:

```bash
cargo run -p ch34x-installer -- detect
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-installer -- fix
cargo run -p ch34x-installer -- --json fix
cargo run -p ch34x-installer -- bootstrap
cargo run -p ch34x-installer -- bootstrap --apply
cargo run -p ch34x-installer -- install
cargo run -p ch34x-installer -- validate --port /dev/ttyUSB0
```

Doctor:

```bash
cargo run -p ch34x-doctor -- --json
```

## Installation Guides by OS

- Linux: `docs/INSTALL_LINUX.md`
- Windows: `docs/INSTALL_WINDOWS.md`
- macOS: `docs/INSTALL_MACOS.md`

## Troubleshooting by OS

Use `docs/TROUBLESHOOTING.md` for per-platform troubleshooting steps:

- Linux issues (`ch341` module, `udev`, permissions, `/dev/ttyUSB*`)
- Windows issues (driver binding, COM port visibility, signature/policy)
- macOS issues (device nodes, policy prompts, notarization constraints)

## Testing Strategy

- Unit tests: pure domain behavior and core contracts.
- Integration tests: crate-level interactions with mocked platform adapters.
- E2E tests: CLI smoke tests executing compiled binaries.

Run all tests:

```bash
cargo test --workspace
```

## Linux Verification Checklist

Use this checklist to verify Linux behavior end-to-end:

```bash
source "$HOME/.cargo/env"
cargo run -p ch34x-installer -- --json bootstrap
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-installer -- --json fix
cargo run -p ch34x-doctor -- --json
cargo test --workspace
```

Recommended when hardware is connected:

- Confirm `driver_state` and `available_ports` in installer JSON output.
- Validate one real port path using `validate --port /dev/ttyUSB0` (or your detected port).

## DX-Friendly Bootstrap

The installer provides a dedicated prerequisites workflow:

- `bootstrap` runs in dry-run mode and reports what is missing.
- `bootstrap --apply` attempts installation where automation is supported.
- If elevated privileges are required, the CLI prints explicit next actions.

Use JSON mode for automation:

```bash
cargo run -p ch34x-installer -- --json bootstrap
cargo run -p ch34x-installer -- --json bootstrap --apply
```

`bootstrap` and `fix` JSON payloads include a `schema_version` field for machine consumers.

## Quality Gates

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Contribution Notes

- Keep platform-specific code in OS adapter modules.
- Avoid `unwrap()` in production paths.
- Add or update tests for every behavioral change.
- Update relevant docs when installation or diagnostics behavior changes.
