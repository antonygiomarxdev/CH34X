use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{BootstrapReport, InstallerPlatform, Prerequisite, synthetic_device};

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

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        let prerequisites = vec![
            Prerequisite {
                name: "PowerShell".to_string(),
                installed: true,
                install_command: None,
                details: "Available on supported Windows versions".to_string(),
            },
            Prerequisite {
                name: "PnPUtil".to_string(),
                installed: true,
                install_command: None,
                details: "Built into Windows 10/11".to_string(),
            },
            Prerequisite {
                name: "Signed CH34X driver package".to_string(),
                installed: false,
                install_command: Some(
                    "Install the vendor-signed CH34X package and reconnect the board".to_string(),
                ),
                details: "Driver package detection will be implemented in a later feature"
                    .to_string(),
            },
        ];

        let mut warnings = vec![
            "Administrator privileges are usually required for driver installation.".to_string(),
        ];
        if apply {
            warnings.push(
                "Automatic driver package installation is not yet available on Windows; follow the manual step in the report."
                    .to_string(),
            );
        }

        Ok(BootstrapReport {
            os: "windows".to_string(),
            apply_mode: apply,
            is_elevated: false,
            prerequisites,
            actions_run: Vec::new(),
            warnings,
            next_steps: vec![
                "Install or update the signed CH34X driver package.".to_string(),
                "Open Device Manager and confirm the COM port is present.".to_string(),
                "Run `ch34x-installer --json detect` and `ch34x-doctor --json`.".to_string(),
            ],
        })
    }
}
