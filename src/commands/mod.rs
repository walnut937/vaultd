use crate::core;
use crate::storage;

pub fn handle_init() {
    core::init::init_project();
}

pub fn handle_set(pair: String) {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    let parts: Vec<&str> = pair.splitn(2, "=").collect();
    if parts.len() != 2 {
        eprintln!("Invalid format. Use Key=Value");
        return;
    }

    let key = parts[0];
    let value = parts[1];

    if let Err(e) = storage::save_secret(key, value) {
        eprintln!("Failed to save secrets: {}", e);
        return;
    }
}

pub fn handle_get(key: String) {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    match storage::get_secret(&key) {
        Ok(Some(value)) => {
            println!("{}", value);
        }
        Ok(None) => {
            println!("Key not found");
        }
        Err(e) => {
            eprintln!("Failed to get secret: {}", e);
        }
    }
}

pub fn handle_delete(key: String) {
    if let Err(e) = core::project::ensure_project_exists() {
        eprintln!("{}", e);
        return;
    }

    match storage::delete_secret(&key) {
        Ok(Some(_value)) => {
            println!("Key deleted: {}", key);
        }
        Ok(None) => {
            eprintln!("Key not found");
        }
        Err(e) => {
            eprintln!("Failed to delete secrets: {}", e);
        }
    }
}
