use std::process::Command;

#[test]
fn e2e_report_json_has_recommendations() {
    let bin = env!("CARGO_BIN_EXE_ch34x-doctor");
    let output = Command::new(bin)
        .arg("--json")
        .output()
        .expect("binary should execute");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("valid utf8");
    assert!(stdout.contains("recommendations"));
    assert!(stdout.contains("schema_version"));
}
