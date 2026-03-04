use std::fs;
use std::process::Command;

use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{BootstrapReport, InstallerPlatform, Prerequisite, synthetic_device};

pub struct CurrentPlatform;

impl InstallerPlatform for CurrentPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
        // TODO: replace synthetic fallback with rusb probing.
        Ok(vec![synthetic_device()])
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        let module_path = "/sys/module/ch341";
        let state = if fs::metadata(module_path).is_ok() {
            DriverState::Installed
        } else {
            DriverState::Missing
        };

        Ok(InstallStatus {
            os: "linux".to_string(),
            driver_state: state,
            available_ports: Vec::new(),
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
            os: "linux".to_string(),
            apply_mode: apply,
            is_elevated,
            prerequisites,
            actions_run,
            warnings,
            next_steps,
        })
    }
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
