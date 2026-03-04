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

        if let Ok(output) = run_powershell(
            "Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPDeviceID -match 'VID_1A86' } | Select-Object -ExpandProperty Name",
        ) {
            for (index, line) in output.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }

                devices.push(DeviceInfo {
                    usb_id: UsbId {
                        vendor_id: CH34X_VENDOR_ID,
                        product_id: COMMON_CH34X_PRODUCT_IDS[0],
                    },
                    bus: None,
                    address: u8::try_from(index + 1).ok(),
                    description: trimmed.to_string(),
                });
            }
        }

        if devices.is_empty() {
            devices.push(synthetic_device());
        }

        Ok(devices)
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        let ports = serial_ports();
        let has_vendor_device = has_ch34x_pnp_entity();

        Ok(InstallStatus {
            os: "windows".to_string(),
            driver_state: if has_vendor_device && !ports.is_empty() {
                DriverState::Installed
            } else if has_vendor_device {
                DriverState::Missing
            } else {
                DriverState::Unknown
            },
            available_ports: ports,
            notes: vec![
                "Use a signed CH34X driver package for native COM support.".to_string(),
                "Run bootstrap first to verify prerequisites and privilege requirements."
                    .to_string(),
            ],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        let ports = serial_ports();
        let exists = ports.iter().any(|item| item.eq_ignore_ascii_case(port));
        Ok(PortValidationResult {
            port: port.to_string(),
            exists,
            writable: exists,
            details: if exists {
                format!("{port} is visible in Windows serial ports")
            } else {
                format!("{port} not found. Available ports: {}", ports.join(", "))
            },
        })
    }

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        let has_driver = has_ch34x_pnp_entity();
        let is_elevated = is_elevated_shell();

        let prerequisites = vec![
            Prerequisite {
                name: "PowerShell".to_string(),
                installed: command_exists("powershell"),
                install_command: None,
                details: "Available on supported Windows versions".to_string(),
            },
            Prerequisite {
                name: "PnPUtil".to_string(),
                installed: command_exists("pnputil"),
                install_command: None,
                details: "Built into Windows 10/11".to_string(),
            },
            Prerequisite {
                name: "Signed CH34X driver package".to_string(),
                installed: has_driver,
                install_command: Some(
                    "pnputil /add-driver <path-to-signed-inf> /install".to_string(),
                ),
                details: if has_driver {
                    "Detected at least one PnP entity with VID_1A86".to_string()
                } else {
                    "No CH34X PnP entity detected yet".to_string()
                },
            },
        ];

        let mut warnings = Vec::new();
        if !is_elevated {
            warnings.push(
                "Administrator privileges are usually required for driver installation. Open an elevated PowerShell if needed.".to_string(),
            );
        }

        let mut actions_run = Vec::new();
        if apply {
            let scan = run_cmd("pnputil /scan-devices");
            actions_run.push(format!("pnputil /scan-devices -> {scan}"));
        }

        Ok(BootstrapReport {
            schema_version: INSTALLER_SCHEMA_VERSION.to_string(),
            os: "windows".to_string(),
            apply_mode: apply,
            is_elevated,
            health: derive_bootstrap_health(&prerequisites, &warnings),
            prerequisites,
            actions_run,
            warnings,
            next_steps: vec![
                "Install or update the signed CH34X driver package.".to_string(),
                "Open Device Manager and confirm the COM port is present.".to_string(),
                "Run `ch34x-installer --json detect` and `ch34x-doctor --json`.".to_string(),
            ],
        })
    }
}

fn command_exists(command: &str) -> bool {
    Command::new("cmd")
        .args(["/C", &format!("where {command} >nul 2>nul")])
        .status()
        .is_ok_and(|status| status.success())
}

fn run_powershell(script: &str) -> Result<String, CoreError> {
    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", script])
        .output()
        .map_err(CoreError::Io)?;

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn run_cmd(command: &str) -> String {
    match Command::new("cmd").args(["/C", command]).status() {
        Ok(status) => status.to_string(),
        Err(err) => format!("error: {err}"),
    }
}

fn serial_ports() -> Vec<String> {
    let output = run_powershell("[System.IO.Ports.SerialPort]::GetPortNames() -join ','")
        .unwrap_or_default();
    if output.is_empty() {
        return Vec::new();
    }

    output
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn has_ch34x_pnp_entity() -> bool {
    run_powershell(
        "$dev = Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPDeviceID -match 'VID_1A86' } | Select-Object -First 1; if ($dev) { '1' } else { '0' }",
    )
    .is_ok_and(|out| out.trim() == "1")
}

fn is_elevated_shell() -> bool {
    run_powershell(
        "[Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent() | ForEach-Object { $_.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator) }",
    )
    .is_ok_and(|out| out.eq_ignore_ascii_case("true"))
}
