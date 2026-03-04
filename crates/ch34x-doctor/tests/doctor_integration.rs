use ch34x_core::{DriverState, InstallStatus};

#[test]
fn integration_generate_report_contains_support_summary() {
    let status = InstallStatus {
        os: "linux".to_string(),
        driver_state: DriverState::Unknown,
        available_ports: vec![],
        notes: vec!["scaffold".to_string()],
    };

    let report = ch34x_doctor::generate_report(status);
    assert!(!report.support_summary.is_empty());
}
