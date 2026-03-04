use anyhow::Result;
use ch34x_core::{DriverState, InstallStatus};
use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "ch34x-doctor")]
#[command(about = "Diagnose CH34x installation and compatibility")]
struct Cli {
    #[arg(long)]
    json: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let status = InstallStatus {
        os: std::env::consts::OS.to_string(),
        driver_state: DriverState::Unknown,
        available_ports: Vec::new(),
        notes: vec!["Diagnosis scaffold: backend checks are in progress".to_string()],
    };
    let report = ch34x_doctor::generate_report(status);

    if cli.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("OS: {}", report.os);
        println!("Arch: {}", report.rust_target);
        println!("Driver state: {:?}", report.install_status.driver_state);
        for rec in report.recommendations {
            println!("- {rec}");
        }
    }

    Ok(())
}
