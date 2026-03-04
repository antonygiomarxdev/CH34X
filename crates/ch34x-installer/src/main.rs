use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "ch34x-installer")]
#[command(about = "CH34x installer and validation CLI")]
struct Cli {
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Detect,
    Install,
    Fix,
    Bootstrap {
        #[arg(long)]
        apply: bool,
    },
    Validate {
        #[arg(long)]
        port: String,
    },
}

fn print_json<T: serde::Serialize>(payload: &T) -> Result<()> {
    let out = serde_json::to_string_pretty(payload)?;
    println!("{out}");
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let platform = ch34x_installer::os::CurrentPlatform;

    match cli.command {
        Command::Detect => {
            let response = ch34x_installer::detect(&platform)?;
            if cli.json {
                print_json(&response)?;
            } else {
                println!("Detected {} CH34x device(s)", response.devices.len());
                println!("Driver state: {:?}", response.install_status.driver_state);
            }
        }
        Command::Install => {
            let response = ch34x_installer::install(&platform)?;
            if cli.json {
                print_json(&response)?;
            } else {
                println!("Install status: {:?}", response.status.driver_state);
                for step in response.next_steps {
                    println!("- {step}");
                }
            }
        }
        Command::Fix => {
            let response = ch34x_installer::fix(&platform)?;
            if cli.json {
                print_json(&response)?;
            } else {
                println!("Schema: {}", response.schema_version);
                println!("OS: {}", response.os);
                println!("Bootstrap health: {:?}", response.bootstrap.health);
                println!("Detected devices: {}", response.detect.devices.len());
                println!("Install status: {:?}", response.install_status.driver_state);
                println!("Doctor recommendations:");
                for rec in response.doctor_recommendations {
                    println!("- {rec}");
                }
            }
        }
        Command::Bootstrap { apply } => {
            let response = ch34x_installer::bootstrap(&platform, apply)?;
            if cli.json {
                print_json(&response)?;
            } else {
                println!("Schema: {}", response.schema_version);
                println!("OS: {}", response.os);
                println!("Apply mode: {}", response.apply_mode);
                println!("Elevated: {}", response.is_elevated);
                println!("Health: {:?}", response.health);
                println!("Prerequisites:");
                for p in response.prerequisites {
                    println!(
                        "- {} [{}] {}",
                        p.name,
                        if p.installed { "installed" } else { "missing" },
                        p.details
                    );
                    if let Some(command) = p.install_command {
                        println!("  suggested: {command}");
                    }
                }
                if !response.actions_run.is_empty() {
                    println!("Actions:");
                    for action in response.actions_run {
                        println!("- {action}");
                    }
                }
                if !response.warnings.is_empty() {
                    println!("Warnings:");
                    for warning in response.warnings {
                        println!("- {warning}");
                    }
                }
                println!("Next steps:");
                for step in response.next_steps {
                    println!("- {step}");
                }
            }
        }
        Command::Validate { port } => {
            let response = ch34x_installer::validate(&platform, &port)?;
            if cli.json {
                print_json(&response)?;
            } else {
                println!("Port: {}", response.port);
                println!("Exists: {}", response.exists);
                println!("Writable: {}", response.writable);
                println!("Details: {}", response.details);
            }
        }
    }

    Ok(())
}
