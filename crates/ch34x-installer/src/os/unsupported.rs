use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{BootstrapHealth, BootstrapReport, INSTALLER_SCHEMA_VERSION, InstallerPlatform};

pub struct CurrentPlatform;

impl InstallerPlatform for CurrentPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
        Ok(Vec::new())
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        Ok(InstallStatus {
            os: std::env::consts::OS.to_string(),
            driver_state: DriverState::Unknown,
            available_ports: Vec::new(),
            notes: vec!["Unsupported operating system".to_string()],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        Ok(PortValidationResult {
            port: port.to_string(),
            exists: false,
            writable: false,
            details: "Unsupported operating system".to_string(),
        })
    }

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        Ok(BootstrapReport {
            schema_version: INSTALLER_SCHEMA_VERSION.to_string(),
            os: std::env::consts::OS.to_string(),
            apply_mode: apply,
            is_elevated: false,
            health: BootstrapHealth::Blocked,
            prerequisites: Vec::new(),
            actions_run: Vec::new(),
            warnings: vec!["This operating system is not officially supported yet.".to_string()],
            next_steps: vec![
                "Use a supported OS baseline (Windows 10/11, macOS 10.13+, Ubuntu 18.04+/Debian 10+)."
                    .to_string(),
            ],
        })
    }
}
