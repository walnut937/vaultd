use std::fs;
use std::path::Path;

pub fn init_project() {
    let vault_path = Path::new(".vaultd");

    if vault_path.exists() {
        eprintln!("Error: .vaultd already exists in this directory");
        return;
    }

    match fs::create_dir(vault_path) {
        Ok(_) => println!("Vault initialised successfully"),
        Err(e) => println!("Failed to created .vaultd: {}", e),
    }
}
