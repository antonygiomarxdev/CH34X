use ch34x_core::{InstallStatus, support_targets};
use serde::Serialize;

pub const DOCTOR_SCHEMA_VERSION: &str = "ch34x-doctor/v1";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DoctorReport {
    pub schema_version: String,
    pub os: String,
    pub rust_target: String,
    pub install_status: InstallStatus,
    pub support_summary: Vec<String>,
    pub recommendations: Vec<String>,
}

pub fn generate_report(status: InstallStatus) -> DoctorReport {
    let support_summary = support_targets()
        .into_iter()
        .map(|target| {
            format!(
                "{}: {} ({:?})",
                target.platform, target.baseline, target.level
            )
        })
        .collect();

    DoctorReport {
        schema_version: DOCTOR_SCHEMA_VERSION.to_string(),
        os: std::env::consts::OS.to_string(),
        rust_target: std::env::consts::ARCH.to_string(),
        install_status: status,
        support_summary,
        recommendations: vec![
            "Run `ch34x-installer detect --json` after plugging your board".to_string(),
            "If no serial port appears, verify OS driver policy and permissions".to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use ch34x_core::{DriverState, InstallStatus};

    use super::{DOCTOR_SCHEMA_VERSION, generate_report};

    #[test]
    fn report_includes_recommendations() {
        let status = InstallStatus {
            os: "linux".to_string(),
            driver_state: DriverState::Installed,
            available_ports: vec!["/dev/ttyUSB0".to_string()],
            notes: vec!["ok".to_string()],
        };
        let report = generate_report(status);
        assert_eq!(report.schema_version, DOCTOR_SCHEMA_VERSION);
        assert!(!report.recommendations.is_empty());
        assert!(!report.support_summary.is_empty());
    }
}
