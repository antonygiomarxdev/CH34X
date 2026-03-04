use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};
use ch34x_installer::{
    BootstrapHealth, BootstrapReport, InstallerPlatform, Prerequisite, bootstrap, detect, fix,
    install, synthetic_device, validate,
};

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

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        Ok(BootstrapReport {
            schema_version: "ch34x-installer/v1".to_string(),
            os: "linux".to_string(),
            apply_mode: apply,
            is_elevated: false,
            health: BootstrapHealth::Ready,
            prerequisites: vec![Prerequisite {
                name: "pkg-config".to_string(),
                installed: true,
                install_command: None,
                details: "ok".to_string(),
            }],
            actions_run: Vec::new(),
            warnings: Vec::new(),
            next_steps: vec!["detect".to_string()],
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

#[test]
fn integration_bootstrap_reports_mode() {
    let out = bootstrap(&MockPlatform, true).expect("bootstrap should succeed");
    assert!(out.apply_mode);
    assert_eq!(out.os, "linux");
    assert_eq!(out.health, BootstrapHealth::Ready);
    assert_eq!(out.schema_version, "ch34x-installer/v1");
}

#[test]
fn integration_fix_returns_doctor_recommendations() {
    let out = fix(&MockPlatform).expect("fix should succeed");
    assert_eq!(out.schema_version, "ch34x-installer/v1");
    assert!(!out.doctor_recommendations.is_empty());
}
