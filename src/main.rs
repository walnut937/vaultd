use clap::{Parser, Subcommand};

pub mod commands;
pub mod core;
pub mod encryption;
pub mod storage;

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
    Delete { key: String },
    GetKeys,
    CountKeys,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init => commands::handle_init(),
        Commands::Set { pair } => commands::handle_set(pair),
        Commands::Get { key } => commands::handle_get(key),
        Commands::Delete { key } => commands::handle_delete(key),
        Commands::GetKeys => commands::handle_keys(),
        Commands::CountKeys => commands::handle_count_keys(),
    }
}
