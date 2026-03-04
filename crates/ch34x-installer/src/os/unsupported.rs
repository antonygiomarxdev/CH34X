use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::InstallerPlatform;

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
}
