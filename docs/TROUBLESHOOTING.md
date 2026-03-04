# Troubleshooting by Operating System

## Linux

### Symptom: No `/dev/ttyUSB*` device appears

1. Check kernel logs:

```bash
dmesg | tail -n 50
```

2. Verify module status:

```bash
lsmod | grep ch341
```

3. Verify permissions and group membership:

```bash
id
ls -l /dev/ttyUSB*
```

### Symptom: Permission denied opening serial port

1. Ensure your user is in `dialout`.
2. Re-login after group updates.
3. Confirm udev rule is applied.

### Symptom: `error -71` / `unable to enumerate USB device`

This error happens before the CH34X driver is loaded. It usually indicates a USB link problem (cable/port/power/signal integrity).

Typical kernel lines:

- `device descriptor read/64, error -71`
- `Device not responding to setup address`
- `unable to enumerate USB device`

Recovery sequence:

1. Replace the USB cable with a known data cable (not charge-only).
2. Move to a direct USB port (prefer USB 2.0), avoid hubs/adapters.
3. Disconnect all external wiring from the board and test only USB.
4. Re-test on another machine to isolate host vs board issue.
5. Inspect board USB connector for loose contact or physical damage.

Optional software mitigation (Linux host power management):

```bash
echo -1 | sudo tee /sys/module/usbcore/parameters/autosuspend
```

Then unplug/replug and test again.

Validation commands:

```bash
lsusb
dmesg | tail -n 120
ls -l /dev/ttyUSB* /dev/ttyACM* 2>/dev/null
cargo run -p ch34x-installer -- --json detect
```

Expected behavior after successful enumeration:

- Device appears in `lsusb` (often `1a86:xxxx` for WCH CH34X).
- A serial node appears (`/dev/ttyUSB*` or `/dev/ttyACM*`).
- Installer `detect` reports one or more devices.

### Linux Diagnostic Runbook (copy-paste)

Run this sequence and keep outputs when reporting issues:

```bash
source "$HOME/.cargo/env"
cargo run -p ch34x-installer -- --json bootstrap
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-installer -- --json fix
cargo run -p ch34x-doctor -- --json
dmesg | tail -n 80
lsmod | grep ch341
ls -l /dev/ttyUSB* /dev/ttyACM* 2>/dev/null
```

Attach the JSON outputs and command results to make triage faster.

## Windows

### Symptom: Device detected but no COM port

1. Open Device Manager and inspect USB and Ports sections.
2. Reinstall the signed CH34X driver package.
3. Try unplug/replug and a different USB cable.

### Symptom: Driver install blocked

1. Use an elevated shell.
2. Confirm driver signature policy requirements.
3. Validate Windows Update and certificate trust chain.

## macOS

### Symptom: Device visible in USB tree but no serial node

1. Check for `/dev/tty.*` and `/dev/cu.*` entries.
2. Reinstall a compatible driver package.
3. Review Security & Privacy prompts for blocked system software.

### Symptom: Installer blocked by system policy

1. Use signed and notarized packages for distribution.
2. Apply system approval in Security settings when prompted.

## Cross-Platform Diagnostic Commands

```bash
cargo run -p ch34x-installer -- --json detect
cargo run -p ch34x-doctor -- --json
```

Use JSON output for bug reports and attach the complete command output.
