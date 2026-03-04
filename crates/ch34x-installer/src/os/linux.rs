use std::fs;

use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{InstallerPlatform, synthetic_device};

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
}
