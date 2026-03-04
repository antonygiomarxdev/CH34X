use std::fs;
use std::process::Command;

use ch34x_core::{
    CH34X_VENDOR_ID, COMMON_CH34X_PRODUCT_IDS, CoreError, DeviceInfo, DriverState, InstallStatus,
    PortValidationResult, UsbId,
};

use crate::{
    BootstrapReport, INSTALLER_SCHEMA_VERSION, InstallerPlatform, Prerequisite,
    derive_bootstrap_health, synthetic_device,
};

pub struct CurrentPlatform;

impl InstallerPlatform for CurrentPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
        let mut devices = Vec::new();

        let serial_nodes = serial_nodes();
        for (index, node) in serial_nodes.iter().enumerate() {
            devices.push(DeviceInfo {
                usb_id: UsbId {
                    vendor_id: CH34X_VENDOR_ID,
                    product_id: COMMON_CH34X_PRODUCT_IDS[0],
                },
                bus: None,
                address: u8::try_from(index + 1).ok(),
                description: format!("CH34x serial node detected: {node}"),
            });
        }

        if devices.is_empty() && has_usb_vendor_1a86() {
            devices.push(DeviceInfo {
                usb_id: UsbId {
                    vendor_id: CH34X_VENDOR_ID,
                    product_id: COMMON_CH34X_PRODUCT_IDS[0],
                },
                bus: None,
                address: None,
                description: "CH34x USB device detected via ioreg".to_string(),
            });
        }

        if devices.is_empty() {
            devices.push(synthetic_device());
        }

        Ok(devices)
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        let nodes = serial_nodes();
        Ok(InstallStatus {
            os: "macos".to_string(),
            driver_state: if nodes.is_empty() {
                DriverState::Missing
            } else {
                DriverState::Installed
            },
            available_ports: nodes,
            notes: vec![
                "Use a notarized pkg and verify the driver policy for this macOS version"
                    .to_string(),
            ],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        let exists = std::path::Path::new(port).exists();
        let writable = if exists {
            fs::OpenOptions::new().write(true).open(port).is_ok()
        } else {
            false
        };
        Ok(PortValidationResult {
            port: port.to_string(),
            exists,
            writable,
            details: if exists {
                if writable {
                    "Port path exists and is writable".to_string()
                } else {
                    "Port path exists but current user cannot open it for writing".to_string()
                }
            } else {
                "Port path not found".to_string()
            },
        })
    }

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        let xcode_installed = run_command("xcode-select", ["-p"]).is_ok();
        let driver_present = !serial_nodes().is_empty() || has_usb_vendor_1a86();

        let prerequisites = vec![
            Prerequisite {
                name: "Xcode Command Line Tools".to_string(),
                installed: xcode_installed,
                install_command: if xcode_installed {
                    None
                } else {
                    Some("xcode-select --install".to_string())
                },
                details: if xcode_installed {
                    "Detected via xcode-select".to_string()
                } else {
                    "Required for native build tooling".to_string()
                },
            },
            Prerequisite {
                name: "Compatible CH34X driver package".to_string(),
                installed: driver_present,
                install_command: if driver_present {
                    None
                } else {
                    Some("Install a driver package compatible with your macOS version".to_string())
                },
                details: "Modern macOS may enforce stricter policies and approvals".to_string(),
            },
        ];

        let mut warnings = vec![
            "System policy prompts may block unsigned or non-notarized installers.".to_string(),
        ];
        let mut actions_run = Vec::new();
        if apply {
            if !xcode_installed {
                let status = run_command("xcode-select", ["--install"])
                    .map(|_| "ok".to_string())
                    .unwrap_or_else(|err| format!("error: {err}"));
                actions_run.push(format!("xcode-select --install -> {status}"));
            }
            warnings.push(
                "Automatic package installation is limited on macOS; follow the suggested commands and system prompts."
                    .to_string(),
            );
        }

        Ok(BootstrapReport {
            schema_version: INSTALLER_SCHEMA_VERSION.to_string(),
            os: "macos".to_string(),
            apply_mode: apply,
            is_elevated: false,
            health: derive_bootstrap_health(&prerequisites, &warnings),
            prerequisites,
            actions_run,
            warnings,
            next_steps: vec![
                "Install Xcode Command Line Tools if missing.".to_string(),
                "Install a compatible CH34X driver and approve any system security prompt."
                    .to_string(),
                "Run `ch34x-installer --json detect` and `ch34x-doctor --json`.".to_string(),
            ],
        })
    }
}

fn run_command<const N: usize>(program: &str, args: [&str; N]) -> Result<String, CoreError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(CoreError::Io)?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn serial_nodes() -> Vec<String> {
    let entries = fs::read_dir("/dev");
    let Ok(entries) = entries else {
        return Vec::new();
    };

    let mut nodes: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| {
            name.starts_with("tty.wchusbserial")
                || name.starts_with("cu.wchusbserial")
                || name.starts_with("tty.usbserial")
                || name.starts_with("cu.usbserial")
        })
        .map(|name| format!("/dev/{name}"))
        .collect();

    nodes.sort();
    nodes
}

fn has_usb_vendor_1a86() -> bool {
    run_command("ioreg", ["-p", "IOUSB", "-l"])
        .is_ok_and(|out| out.to_lowercase().contains("0x1a86"))
}
