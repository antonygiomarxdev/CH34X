# Support Matrix

This project uses three compatibility levels:

- `Supported`: validated in CI and targeted for production use.
- `ExtendedCompatibility`: expected to work, tested less frequently.
- `BestEffort`: no strict guarantees; community feedback driven.

## Baseline Targets

- Windows 10/11: `Supported`
- macOS 10.13+: `Supported`
- Ubuntu 18.04+ and Debian 10+: `Supported`

## Notes

- Native COM/TTY behavior relies on OS driver policy and installed driver package.
- Diagnostics fallback remains available through toolkit commands while native integration evolves.

## Implementation Status (March 2026)

- Linux: `MVP+` (sysfs detection, serial port discovery, bootstrap health, fix flow).
- Windows: `MVP` (practical detection/validation and bootstrap guidance, still needs full installer automation path).
- macOS: `MVP` (practical detection/validation and bootstrap guidance, still needs signed installer automation path).

## Production Gaps

- Signed installer packaging and distribution automation.
- Native end-to-end driver install orchestration for Windows/macOS.
- Extended hardware validation matrix across chip variants and OS patch levels.
