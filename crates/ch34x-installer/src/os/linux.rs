use std::fs;
use std::path::{Path, PathBuf};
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
        let devices = detect_devices_from_sysfs(Path::new("/sys/bus/usb/devices"))?;
        if devices.is_empty() {
            Ok(vec![synthetic_device()])
        } else {
            Ok(devices)
        }
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        let module_path = "/sys/module/ch341";
        let available_ports = list_linux_serial_ports(Path::new("/dev"));
        let state = if fs::metadata(module_path).is_ok() || !available_ports.is_empty() {
            DriverState::Installed
        } else {
            DriverState::Missing
        };

        Ok(InstallStatus {
            os: "linux".to_string(),
            driver_state: state,
            available_ports,
            notes: vec![
                "Install udev rules and ensure your user is in the dialout group".to_string(),
            ],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        let metadata = fs::metadata(port);
        match metadata {
            Ok(_) => Ok(PortValidationResult {
                port: port.to_string(),
                exists: true,
                writable: fs::OpenOptions::new().write(true).open(port).is_ok(),
                details: "Port exists".to_string(),
            }),
            Err(err) => Ok(PortValidationResult {
                port: port.to_string(),
                exists: false,
                writable: false,
                details: err.to_string(),
            }),
        }
    }

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        let mut prerequisites = vec![
            make_prerequisite(
                "pkg-config",
                "sudo apt update && sudo apt install -y pkg-config",
            ),
            make_prerequisite(
                "gcc",
                "sudo apt update && sudo apt install -y build-essential",
            ),
            make_prerequisite("udevadm", "sudo apt update && sudo apt install -y udev"),
        ];

        let mut actions_run = Vec::new();
        let mut warnings = Vec::new();
        let is_elevated = is_root();

        if apply {
            for prereq in &mut prerequisites {
                if prereq.installed {
                    continue;
                }

                if let Some(cmd) = prereq.install_command.as_ref() {
                    let status = run_shell_command(cmd);
                    actions_run.push(format!("{cmd} -> {}", status));
                    prereq.installed = command_exists(&prereq.name);
                    if !prereq.installed {
                        warnings.push(format!(
                            "Failed to install {} automatically. Please run: {}",
                            prereq.name, cmd
                        ));
                    }
                }
            }
        }

        if !is_elevated {
            warnings.push(
                "Some operations may require elevated privileges. Re-run with sudo if installation fails."
                    .to_string(),
            );
        }

        let mut next_steps = vec![
            "Run `ch34x-installer --json detect` to verify the board is visible.".to_string(),
            "Run `ch34x-doctor --json` and keep the output for troubleshooting.".to_string(),
        ];

        if !apply {
            next_steps.insert(
                0,
                "Run `ch34x-installer bootstrap --apply` to auto-install missing prerequisites."
                    .to_string(),
            );
        }

        Ok(BootstrapReport {
            schema_version: INSTALLER_SCHEMA_VERSION.to_string(),
            os: "linux".to_string(),
            apply_mode: apply,
            is_elevated,
            health: derive_bootstrap_health(&prerequisites, &warnings),
            prerequisites,
            actions_run,
            warnings,
            next_steps,
        })
    }
}

fn detect_devices_from_sysfs(base: &Path) -> Result<Vec<DeviceInfo>, CoreError> {
    if !base.exists() {
        return Ok(Vec::new());
    }

    let mut devices = Vec::new();
    for entry in fs::read_dir(base)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let Some(vendor) = read_hex_u16(path.join("idVendor")) else {
            continue;
        };
        let Some(product) = read_hex_u16(path.join("idProduct")) else {
            continue;
        };

        if vendor != CH34X_VENDOR_ID || !COMMON_CH34X_PRODUCT_IDS.contains(&product) {
            continue;
        }

        let manufacturer = read_trimmed(path.join("manufacturer")).unwrap_or_default();
        let product_name = read_trimmed(path.join("product")).unwrap_or_default();
        let bus = read_trimmed(path.join("busnum")).and_then(|v| v.parse::<u8>().ok());
        let address = read_trimmed(path.join("devnum")).and_then(|v| v.parse::<u8>().ok());

        let description = if manufacturer.is_empty() && product_name.is_empty() {
            format!("CH34x USB device {:04x}:{:04x}", vendor, product)
        } else {
            format!("{} {}", manufacturer, product_name)
                .trim()
                .to_string()
        };

        devices.push(DeviceInfo {
            usb_id: UsbId {
                vendor_id: vendor,
                product_id: product,
            },
            bus,
            address,
            description,
        });
    }

    Ok(devices)
}

fn read_trimmed(path: PathBuf) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|data| data.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn read_hex_u16(path: PathBuf) -> Option<u16> {
    let raw = read_trimmed(path)?;
    let normalized = raw.trim_start_matches("0x").trim_start_matches("0X");
    u16::from_str_radix(normalized, 16).ok()
}

fn list_linux_serial_ports(dev_path: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(dev_path) else {
        return Vec::new();
    };

    let mut ports: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with("ttyUSB") || name.starts_with("ttyACM"))
        .map(|name| format!("/dev/{name}"))
        .collect();
    ports.sort();
    ports
}

fn is_root() -> bool {
    let output = Command::new("id").arg("-u").output();
    match output {
        Ok(data) => String::from_utf8_lossy(&data.stdout).trim() == "0",
        Err(_) => false,
    }
}

fn run_shell_command(command: &str) -> String {
    match Command::new("sh").arg("-c").arg(command).status() {
        Ok(status) => status.to_string(),
        Err(err) => format!("error: {err}"),
    }
}

fn command_exists(command: &str) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(format!("command -v {command} >/dev/null 2>&1"))
        .status()
        .is_ok_and(|status| status.success())
}

fn make_prerequisite(name: &str, install_command: &str) -> Prerequisite {
    let installed = command_exists(name);
    Prerequisite {
        name: name.to_string(),
        installed,
        install_command: if installed {
            None
        } else {
            Some(install_command.to_string())
        },
        details: if installed {
            "Detected in PATH".to_string()
        } else {
            "Missing from PATH".to_string()
        },
    }
}

#[cfg(test)]
mod tests {
    use std::fs::{create_dir_all, write};

    use tempfile::tempdir;

    use super::{detect_devices_from_sysfs, list_linux_serial_ports};

    #[test]
    fn detect_devices_from_sysfs_reads_ch34x_entries() {
        let temp = tempdir().expect("tempdir should be created");
        let usb_dir = temp.path().join("1-1");
        create_dir_all(&usb_dir).expect("usb dir should be created");
        write(usb_dir.join("idVendor"), "1a86\n").expect("vendor should be written");
        write(usb_dir.join("idProduct"), "7523\n").expect("product should be written");
        write(usb_dir.join("manufacturer"), "WCH\n").expect("manufacturer should be written");
        write(usb_dir.join("product"), "USB-SERIAL CH340\n")
            .expect("product name should be written");
        write(usb_dir.join("busnum"), "1\n").expect("busnum should be written");
        write(usb_dir.join("devnum"), "8\n").expect("devnum should be written");

        let devices =
            detect_devices_from_sysfs(temp.path()).expect("detection should read temp sysfs");
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].usb_id.vendor_id, 0x1A86);
        assert_eq!(devices[0].usb_id.product_id, 0x7523);
    }

    #[test]
    fn list_linux_serial_ports_filters_tty_prefixes() {
        let temp = tempdir().expect("tempdir should be created");
        write(temp.path().join("ttyUSB0"), "").expect("ttyUSB should be created");
        write(temp.path().join("ttyACM0"), "").expect("ttyACM should be created");
        write(temp.path().join("null"), "").expect("other device should be created");

        let ports = list_linux_serial_ports(temp.path());
        assert_eq!(ports.len(), 2);
        assert!(ports.iter().any(|p| p.ends_with("ttyUSB0")));
        assert!(ports.iter().any(|p| p.ends_with("ttyACM0")));
    }
}
