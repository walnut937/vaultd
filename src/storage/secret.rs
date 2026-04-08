use crate::encryption;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const VAULT_FILE: &str = ".vaultd/vault.enc";

pub fn load_vault(password: &str) -> Result<HashMap<String, String>, String> {
    let path = Path::new(VAULT_FILE);
    if !path.exists() {
        return Err("Vault file not found. Did you run `vaultd init`?".into());
    }

    let data = fs::read(path).map_err(|e| e.to_string())?;

    if data.len() < 28 {
        return Err("Vault file corrupted".into());
    }

    // Split file: SALT(16) | NONCE(12) | CIPHERTEXT
    let salt = &data[0..16];
    let nonce = &data[16..28];
    let ciphertext = &data[28..];

    let key = encryption::derive_key(password, salt);
    let plaintext = encryption::decrypt(ciphertext, &key, nonce);

    // Parse JSON
    let map: HashMap<String, String> =
        serde_json::from_slice(&plaintext).map_err(|e| e.to_string())?;
    Ok(map)
}

pub fn save_vault(vault: &HashMap<String, String>, password: &str) -> Result<(), String> {
    let path = Path::new(VAULT_FILE);
    if !path.exists() {
        return Err("Vault file not found. Did you run `vaultd init`?".into());
    }

    // Read existing salt
    let data = fs::read(path).map_err(|e| e.to_string())?;
    let salt = &data[0..16];

    let key = encryption::derive_key(password, salt);
    let plaintext = serde_json::to_vec(vault).map_err(|e| e.to_string())?;
    let (ciphertext, nonce) = encryption::encrypt(&plaintext, &key);

    let mut file_data = Vec::new();
    file_data.extend_from_slice(salt);
    file_data.extend_from_slice(&nonce);
    file_data.extend_from_slice(&ciphertext);

    fs::write(path, file_data).map_err(|e| e.to_string())?;

    Ok(())
}

pub fn save_secret(key: &str, value: &str, password: &str) -> Result<(), String> {
    // Load existing vault
    let mut vault = load_vault(password)?;

    // Insert/update the key
    vault.insert(key.to_string(), value.to_string());

    // Save back encrypted
    save_vault(&vault, password)
}

pub fn get_secret(key: &str, password: &str) -> Result<Option<String>, String> {
    let vault = load_vault(password)?;
    Ok(vault.get(key).cloned())
}

pub fn delete_secret(key: &str, password: &str) -> Result<bool, String> {
    let mut vault = load_vault(password)?;

    let existed = vault.remove(key).is_some();

    if existed {
        save_vault(&vault, password)?;
    }

    Ok(existed)
}

pub fn list_keys(password: &str) -> Result<Vec<String>, String> {
    let vault = load_vault(password)?;
    Ok(vault.keys().cloned().collect())
}

pub fn count_keys(password: &str) -> Result<usize, String> {
    let vault = load_vault(password)?;
    Ok(vault.len())
}
