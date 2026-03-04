# macOS Installation Guide

This guide targets macOS 10.13+.

## 1. Install Build Prerequisites

Preferred DX flow:

```bash
source "$HOME/.cargo/env"
cargo run -p ch34x-installer -- bootstrap
cargo run -p ch34x-installer -- bootstrap --apply
```

Install Xcode Command Line Tools:

```bash
xcode-select --install
```

Install Rust (if needed), then build:

```bash
source "$HOME/.cargo/env"
cargo build --workspace --release
```

## 2. Driver and Policy Notes

Native serial behavior depends on macOS version and driver policy.

Recommended flow:

1. Install a compatible CH34X driver package for your macOS version.
2. Reconnect the board.
3. Check serial device nodes such as `/dev/tty.wchusbserial*` or `/dev/cu.wchusbserial*`.

## 3. Validate from CLI

```bash
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-installer -- validate --port /dev/tty.wchusbserial1410
cargo run -p ch34x-doctor -- --json
```

## Notes

- Modern macOS versions may require notarized installer packages.
- Security prompts and system policy approvals can block unsigned driver installs.
