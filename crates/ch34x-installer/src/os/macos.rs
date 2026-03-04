use ch34x_core::{CoreError, DeviceInfo, DriverState, InstallStatus, PortValidationResult};

use crate::{BootstrapReport, InstallerPlatform, Prerequisite, synthetic_device};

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

    fn bootstrap(&self, apply: bool) -> Result<BootstrapReport, CoreError> {
        let prerequisites = vec![
            Prerequisite {
                name: "Xcode Command Line Tools".to_string(),
                installed: false,
                install_command: Some("xcode-select --install".to_string()),
                details: "Required for native build tooling".to_string(),
            },
            Prerequisite {
                name: "Compatible CH34X driver package".to_string(),
                installed: false,
                install_command: Some(
                    "Install a driver package compatible with your macOS version".to_string(),
                ),
                details: "Modern macOS may enforce stricter policies and approvals".to_string(),
            },
        ];

        let mut warnings = vec![
            "System policy prompts may block unsigned or non-notarized installers.".to_string(),
        ];
        if apply {
            warnings.push(
                "Automatic package installation is limited on macOS; follow the suggested commands and system prompts."
                    .to_string(),
            );
        }

        Ok(BootstrapReport {
            os: "macos".to_string(),
            apply_mode: apply,
            is_elevated: false,
            prerequisites,
            actions_run: Vec::new(),
            warnings,
            next_steps: vec![
                "Install Xcode Command Line Tools if missing.".to_string(),
                "Install a compatible CH34X driver and approve any system security prompt."
                    .to_string(),
                "Run `ch34x-installer --json detect` and `ch34x-doctor --json`.".to_string(),
            ],
        })
    }
}
