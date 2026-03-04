use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{InstallerPlatform, synthetic_device};

pub struct CurrentPlatform;

impl InstallerPlatform for CurrentPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
        // TODO: use SetupAPI query to enumerate COM devices bound to CH34x VID/PID.
        Ok(vec![synthetic_device()])
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        Ok(InstallStatus {
            os: "windows".to_string(),
            driver_state: DriverState::Unknown,
            available_ports: Vec::new(),
            notes: vec!["Run elevated installer and validate signed driver package".to_string()],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        Ok(PortValidationResult {
            port: port.to_string(),
            exists: false,
            writable: false,
            details: "Windows COM validation backend pending".to_string(),
        })
    }
}
