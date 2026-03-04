use anyhow::Result;
use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult, UsbId};
use serde::Serialize;

pub mod os;

pub const INSTALLER_SCHEMA_VERSION: &str = "ch34x-installer/v1";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DetectResponse {
    pub devices: Vec<DeviceInfo>,
    pub install_status: InstallStatus,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct InstallResponse {
    pub status: InstallStatus,
    pub next_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Prerequisite {
    pub name: String,
    pub installed: bool,
    pub install_command: Option<String>,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub enum BootstrapHealth {
    Ready,
    Degraded,
    Blocked,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct BootstrapReport {
    pub schema_version: String,
    pub os: String,
    pub apply_mode: bool,
    pub is_elevated: bool,
    pub health: BootstrapHealth,
    pub prerequisites: Vec<Prerequisite>,
    pub actions_run: Vec<String>,
    pub warnings: Vec<String>,
    pub next_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FixReport {
    pub schema_version: String,
    pub os: String,
    pub bootstrap: BootstrapReport,
    pub detect: DetectResponse,
    pub install_status: InstallStatus,
    pub doctor_recommendations: Vec<String>,
}

pub fn derive_bootstrap_health(
    prerequisites: &[Prerequisite],
    warnings: &[String],
) -> BootstrapHealth {
    let missing_required = prerequisites.iter().any(|p| !p.installed);
    if missing_required {
        BootstrapHealth::Blocked
    } else if warnings.is_empty() {
        BootstrapHealth::Ready
    } else {
        BootstrapHealth::Degraded
    }
}

pub trait InstallerPlatform {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError>;
    fn install_driver(&self) -> Result<InstallStatus, CoreError>;
    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError>;
    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError>;
}

pub fn detect(platform: &dyn InstallerPlatform) -> Result<DetectResponse> {
    let devices = platform.detect_devices()?;
    let status = if devices.is_empty() {
        InstallStatus {
            os: std::env::consts::OS.to_string(),
            driver_state: DriverState::Unknown,
            available_ports: vec![],
            notes: vec!["No CH34x device detected".to_string()],
        }
    } else {
        InstallStatus {
            os: std::env::consts::OS.to_string(),
            driver_state: DriverState::Installed,
            available_ports: vec![],
            notes: vec!["CH34x device detected".to_string()],
        }
    };

    Ok(DetectResponse {
        devices,
        install_status: status,
    })
}

pub fn install(platform: &dyn InstallerPlatform) -> Result<InstallResponse> {
    let status = platform.install_driver()?;
    Ok(InstallResponse {
        status,
        next_steps: vec![
            "Reconnect the board and run `ch34x-doctor --json`".to_string(),
            "Validate serial communication with your target toolchain".to_string(),
        ],
    })
}

pub fn validate(platform: &dyn InstallerPlatform, port: &str) -> Result<PortValidationResult> {
    if port.trim().is_empty() {
        return Err(CoreError::InvalidInput("port cannot be empty".to_string()).into());
    }

    platform.validate_port(port).map_err(Into::into)
}

pub fn bootstrap(platform: &dyn InstallerPlatform, apply: bool) -> Result<BootstrapReport> {
    platform.bootstrap(apply).map_err(Into::into)
}

pub fn fix(platform: &dyn InstallerPlatform) -> Result<FixReport> {
    let bootstrap_report = platform.bootstrap(true)?;
    let detect_response = detect(platform)?;
    let install_status = platform.install_driver()?;

    Ok(FixReport {
        schema_version: INSTALLER_SCHEMA_VERSION.to_string(),
        os: std::env::consts::OS.to_string(),
        bootstrap: bootstrap_report,
        detect: detect_response,
        install_status,
        doctor_recommendations: vec![
            "Run `ch34x-doctor --json` and attach output if issues remain.".to_string(),
            "If the port still fails, reconnect board and re-run `ch34x-installer --json detect`."
                .to_string(),
        ],
    })
}

pub fn synthetic_device() -> DeviceInfo {
    DeviceInfo {
        usb_id: UsbId {
            vendor_id: ch34x_core::CH34X_VENDOR_ID,
            product_id: ch34x_core::COMMON_CH34X_PRODUCT_IDS[0],
        },
        bus: Some(1),
        address: Some(1),
        description: "Synthetic CH34x device used for dry-run".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakePlatform;

    impl InstallerPlatform for FakePlatform {
        fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError> {
            Ok(vec![synthetic_device()])
        }

        fn install_driver(&self) -> Result<InstallStatus, CoreError> {
            Ok(InstallStatus {
                os: "linux".to_string(),
                driver_state: DriverState::Installed,
                available_ports: vec!["/dev/ttyUSB0".to_string()],
                notes: vec!["already installed".to_string()],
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
                schema_version: INSTALLER_SCHEMA_VERSION.to_string(),
                os: "linux".to_string(),
                apply_mode: apply,
                is_elevated: false,
                health: BootstrapHealth::Ready,
                prerequisites: vec![Prerequisite {
                    name: "pkg-config".to_string(),
                    installed: true,
                    install_command: None,
                    details: "installed".to_string(),
                }],
                actions_run: Vec::new(),
                warnings: Vec::new(),
                next_steps: vec!["Run detect".to_string()],
            })
        }
    }

    #[test]
    fn detect_returns_devices() {
        let out = detect(&FakePlatform).expect("detect should succeed");
        assert_eq!(out.devices.len(), 1);
        assert_eq!(out.install_status.driver_state, DriverState::Installed);
    }

    #[test]
    fn validate_fails_on_empty_port() {
        let err = validate(&FakePlatform, " ").expect_err("must reject empty port");
        assert!(err.to_string().contains("port cannot be empty"));
    }

    #[test]
    fn bootstrap_reports_apply_mode() {
        let out = bootstrap(&FakePlatform, true).expect("bootstrap should succeed");
        assert!(out.apply_mode);
        assert_eq!(out.os, "linux");
        assert_eq!(out.health, BootstrapHealth::Ready);
    }

    #[test]
    fn fix_includes_doctor_recommendations() {
        let out = fix(&FakePlatform).expect("fix should succeed");
        assert_eq!(out.schema_version, INSTALLER_SCHEMA_VERSION);
        assert!(!out.doctor_recommendations.is_empty());
    }
}
