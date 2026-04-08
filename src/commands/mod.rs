use crate::core;
use crate::storage;
use rpassword::read_password;

/// Initialize vault
pub fn handle_init() {
    core::init::init_project();
}

/// Set a key-value pair
pub fn handle_set(pair: String) {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    println!("Enter master password:");
    let password = read_password().expect("Failed to read password");

    // Split key-value
    let parts: Vec<&str> = pair.splitn(2, '=').collect();
    if parts.len() != 2 {
        eprintln!("Invalid format! Use key=value");
        return;
    }
    let key = parts[0].trim();
    let value = parts[1].trim();

    match storage::save_secret(key, value, &password) {
        Ok(_) => println!("Secret stored successfully!"),
        Err(e) => eprintln!("Failed to store secret: {}", e),
    }
}

/// Get a value by key
pub fn handle_get(key: String) {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    println!("Enter master password:");
    let password = read_password().expect("Failed to read password");

    match storage::get_secret(&key, &password) {
        Ok(Some(value)) => println!("{}", value),
        Ok(None) => eprintln!("Key not found"),
        Err(e) => eprintln!("Failed to get secret: {}", e),
    }
}

/// Delete a key
pub fn handle_delete(key: String) {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    println!("Enter master password:");
    let password = read_password().expect("Failed to read password");

    match storage::delete_secret(&key, &password) {
        Ok(true) => println!("Key deleted: {}", key),
        Ok(false) => eprintln!("Key not found"),
        Err(e) => eprintln!("Failed to delete secret: {}", e),
    }
}

/// print all the keys
pub fn handle_keys() {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    println!("Enter master password:");
    let password = read_password().expect("Failed to read password");

    match storage::list_keys(&password) {
        Ok(keys) => {
            if keys.is_empty() {
                println!("Vault is empty");
            } else {
                println!("Keys in vault:");
                for key in keys {
                    println!("- {}", key);
                }
            }
        }
        Err(e) => eprintln!("Failed to list keys: {}", e),
    }
}

/// count all the existing keys
pub fn handle_count_keys() {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    println!("Enter master password:");
    let password = read_password().expect("Failed to read password");

    match storage::count_keys(&password) {
        Ok(count) => println!("Total keys in vault: {}", count),
        Err(e) => eprintln!("Failed to count keys: {}", e),
    }
}
