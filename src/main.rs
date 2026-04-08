use clap::{Parser, Subcommand};

pub mod core;

#[derive(Parser)]
#[command(name = "vaultd")]
#[command(about = "A simple secret manager", long_about = None)]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Init,
    Set { pair: String },
    Get { key: String },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => {
            core::init::init_project();
        }
        Commands::Set { pair } => {
            println!("Set command with: {}", pair);
        }
        Commands::Get { key } => {
            println!("Get command with key: {}", key);
        }
    }
}
