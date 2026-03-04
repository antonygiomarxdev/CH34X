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
