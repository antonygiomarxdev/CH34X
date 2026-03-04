use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const CH34X_VENDOR_ID: u16 = 0x1A86;
pub const COMMON_CH34X_PRODUCT_IDS: [u16; 4] = [0x7523, 0x5523, 0x55D4, 0xEA60];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsbId {
    pub vendor_id: u16,
    pub product_id: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceInfo {
    pub usb_id: UsbId,
    pub bus: Option<u8>,
    pub address: Option<u8>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DriverState {
    Installed,
    Missing,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstallStatus {
    pub os: String,
    pub driver_state: DriverState,
    pub available_ports: Vec<String>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PortValidationResult {
    pub port: String,
    pub exists: bool,
    pub writable: bool,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SupportLevel {
    Supported,
    ExtendedCompatibility,
    BestEffort,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SupportTarget {
    pub platform: String,
    pub baseline: String,
    pub level: SupportLevel,
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("unsupported operation: {0}")]
    Unsupported(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
}

pub trait DeviceProbe {
    fn detect_devices(&self) -> Result<Vec<DeviceInfo>, CoreError>;
}

pub trait PortValidation {
    fn validate_port(&self, port: &str) -> Result<PortValidationResult, CoreError>;
}

pub fn known_usb_ids() -> Vec<UsbId> {
    COMMON_CH34X_PRODUCT_IDS
        .iter()
        .map(|pid| UsbId {
            vendor_id: CH34X_VENDOR_ID,
            product_id: *pid,
        })
        .collect()
}

pub fn support_targets() -> Vec<SupportTarget> {
    vec![
        SupportTarget {
            platform: "windows".to_string(),
            baseline: "10/11".to_string(),
            level: SupportLevel::Supported,
        },
        SupportTarget {
            platform: "macos".to_string(),
            baseline: "10.13+".to_string(),
            level: SupportLevel::Supported,
        },
        SupportTarget {
            platform: "linux".to_string(),
            baseline: "Ubuntu 18.04+ / Debian 10+".to_string(),
            level: SupportLevel::Supported,
        },
    ]
}

pub fn default_install_status(os: &str) -> InstallStatus {
    InstallStatus {
        os: os.to_string(),
        driver_state: DriverState::Unknown,
        available_ports: Vec::new(),
        notes: vec!["No checks were executed yet".to_string()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_ids_are_vendor_1a86() {
        let all = known_usb_ids();
        assert!(!all.is_empty());
        assert!(all.iter().all(|id| id.vendor_id == CH34X_VENDOR_ID));
    }

    #[test]
    fn support_matrix_has_three_platforms() {
        let matrix = support_targets();
        assert_eq!(matrix.len(), 3);
    }

    #[test]
    fn default_install_status_is_unknown() {
        let status = default_install_status("linux");
        assert_eq!(status.driver_state, DriverState::Unknown);
        assert!(status.notes[0].contains("No checks"));
    }
}
