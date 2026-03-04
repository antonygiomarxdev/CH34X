# Windows Installation Guide

This guide targets Windows 10 and Windows 11.

## 1. Build the Toolkit

Use a Developer PowerShell with Rust installed.

```bash
cargo build --workspace --release
```

## 2. Driver Installation Strategy

CH34X native COM support on Windows depends on a valid signed USB-serial driver package.

Recommended flow:

```bash
cargo run -p ch34x-installer -- bootstrap
cargo run -p ch34x-installer -- bootstrap --apply
```

1. Install the vendor-signed CH34X driver package.
2. Reconnect the board.
3. Confirm a new COM port appears in Device Manager.

## 3. Validate from CLI

```bash
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-installer -- validate --port COM3
cargo run -p ch34x-doctor -- --json
```

## 4. Expected Result

- Device appears in Device Manager under Ports (COM & LPT).
- `validate` returns a successful status for the COM port.

## Notes

- Some setups require elevated permissions for driver installation.
- Production distribution should use signed installer packages.
