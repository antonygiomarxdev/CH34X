# Linux Installation Guide

This guide targets Ubuntu 18.04+ and Debian 10+.

## 1. Install System Dependencies

Preferred DX flow:

```bash
source "$HOME/.cargo/env"
cargo run -p ch34x-installer -- bootstrap
cargo run -p ch34x-installer -- bootstrap --apply
```

Manual fallback:

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libudev-dev
```

## 2. Build the Toolkit

```bash
source "$HOME/.cargo/env"
cargo build --workspace --release
```

## 3. Install Udev Rule (Recommended)

Create `/etc/udev/rules.d/99-ch34x.rules` with:

```text
SUBSYSTEM=="tty", ATTRS{idVendor}=="1a86", MODE="0666", GROUP="dialout"
```

Reload rules:

```bash
sudo udevadm control --reload-rules
sudo udevadm trigger
```

## 4. Ensure User Permissions

```bash
sudo usermod -aG dialout "$USER"
```

Log out and log in again after changing groups.

## 5. Validate Device

```bash
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-installer -- validate --port /dev/ttyUSB0
cargo run -p ch34x-doctor -- --json
```

## Notes

- Linux usually uses the in-kernel `ch341` USB-serial driver.
- If no serial port appears, check `dmesg` and udev permissions first.
