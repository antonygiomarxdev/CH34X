use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{InstallerPlatform, synthetic_device};

pub struct CurrentPlatform;

impl InstallerPlatform for CurrentPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
        // TODO: query IOKit for USB serial devices on macOS.
        Ok(vec![synthetic_device()])
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        Ok(InstallStatus {
            os: "macos".to_string(),
            driver_state: DriverState::Unknown,
            available_ports: Vec::new(),
            notes: vec![
                "Use a notarized pkg and verify the driver policy for this macOS version"
                    .to_string(),
            ],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        let exists = std::path::Path::new(port).exists();
        Ok(PortValidationResult {
            port: port.to_string(),
            exists,
            writable: false,
            details: if exists {
                "Port path exists".to_string()
            } else {
                "Port path not found".to_string()
            },
        })
    }
}
