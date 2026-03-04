use std::process::Command;

#[test]
fn e2e_detect_json_returns_payload() {
    let bin = env!("CARGO_BIN_EXE_ch34x-installer");
    let output = Command::new(bin)
        .arg("--json")
        .arg("detect")
        .output()
        .expect("binary should execute");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("valid utf8");
    assert!(stdout.contains("devices"));
}

#[test]
fn e2e_validate_rejects_empty_port() {
    let bin = env!("CARGO_BIN_EXE_ch34x-installer");
    let output = Command::new(bin)
        .arg("validate")
        .arg("--port")
        .arg("")
        .output()
        .expect("binary should execute");
    assert!(!output.status.success());
}

#[test]
fn e2e_bootstrap_json_returns_prerequisites() {
    let bin = env!("CARGO_BIN_EXE_ch34x-installer");
    let output = Command::new(bin)
        .arg("--json")
        .arg("bootstrap")
        .output()
        .expect("binary should execute");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("valid utf8");
    assert!(stdout.contains("prerequisites"));
    assert!(stdout.contains("health"));
    assert!(stdout.contains("schema_version"));
}

#[test]
fn e2e_fix_json_returns_summary() {
    let bin = env!("CARGO_BIN_EXE_ch34x-installer");
    let output = Command::new(bin)
        .arg("--json")
        .arg("fix")
        .output()
        .expect("binary should execute");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("valid utf8");
    assert!(stdout.contains("doctor_recommendations"));
    assert!(stdout.contains("schema_version"));
}
