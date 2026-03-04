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
