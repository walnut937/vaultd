use crate::encryption::derive_key;
use rand::RngCore;
use rand::rngs::OsRng;
use rpassword::read_password;
use std::fs;
use std::path::Path;

const MIN_PASSWORD_LEN: usize = 8;

pub fn init_project() {
    let vault_path = Path::new(".vaultd");

    if vault_path.exists() {
        eprintln!("Error: .vaultd already exists in this directory");
        return;
    }

    // Create the folder
    if let Err(e) = fs::create_dir(vault_path) {
        eprintln!("Failed to create .vaultd: {}", e);
        return;
    }

    // Prompt for master password with validation
    let password = loop {
        println!("Set a master password (min {} chars):", MIN_PASSWORD_LEN);
        let pass = read_password().expect("Failed to read password");

        if pass.len() < MIN_PASSWORD_LEN {
            eprintln!(
                "Password too short! Must be at least {} characters.",
                MIN_PASSWORD_LEN
            );
            continue;
        }

        println!("Confirm master password:");
        let pass_confirm = read_password().expect("Failed to read password");

        if pass != pass_confirm {
            eprintln!("Passwords do not match! Try again.");
            continue;
        }

        break pass; // Valid password
    };

    // Generate salt for Argon2
    let mut salt = [0u8; 16];
    OsRng.fill_bytes(&mut salt);

    // Derive master key
    let master_key = derive_key(&password, &salt);

    // Save salt + placeholder encrypted empty vault
    let vault_file_path = vault_path.join("vault.enc");

    let empty_data = b"{}";
    let (ciphertext, nonce) = crate::encryption::encrypt(empty_data, &master_key);

    // Write file format: SALT(16) | NONCE(12) | CIPHERTEXT
    let mut file_data = Vec::new();
    file_data.extend_from_slice(&salt);
    file_data.extend_from_slice(&nonce);
    file_data.extend_from_slice(&ciphertext);

    if let Err(e) = fs::write(&vault_file_path, file_data) {
        eprintln!("Failed to write vault file: {}", e);
        return;
    }

    println!(".vaultd initialized successfully with master password!");
}
