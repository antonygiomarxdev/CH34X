use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};
use ch34x_installer::{InstallerPlatform, detect, install, synthetic_device, validate};

struct MockPlatform;

impl InstallerPlatform for MockPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
        Ok(vec![synthetic_device()])
    }

    fn install_driver(&self) -> Result<InstallStatus, CoreError> {
        Ok(InstallStatus {
            os: "linux".to_string(),
            driver_state: DriverState::Installed,
            available_ports: vec!["/dev/ttyUSB0".to_string()],
            notes: vec!["ok".to_string()],
        })
    }

    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError> {
        Ok(PortValidationResult {
            port: port.to_string(),
            exists: true,
            writable: true,
            details: "ok".to_string(),
        })
    }
}

#[test]
fn integration_detect_returns_synthetic_device() {
    let out = detect(&MockPlatform).expect("detect should succeed");
    assert_eq!(out.devices.len(), 1);
}

#[test]
fn integration_install_returns_next_steps() {
    let out = install(&MockPlatform).expect("install should succeed");
    assert_eq!(out.status.driver_state, DriverState::Installed);
    assert!(!out.next_steps.is_empty());
}

#[test]
fn integration_validate_reports_existing_port() {
    let out = validate(&MockPlatform, "/dev/ttyUSB0").expect("validate should succeed");
    assert!(out.exists);
}
