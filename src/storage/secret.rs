use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const SECRET_FILE: &str = ".vaultd/secret.json";

pub fn save_secret(key: &str, value: &str) -> Result<(), String> {
    let path = Path::new(SECRET_FILE);

    // read existing file
    let mut map: HashMap<String, String> = if path.exists() {
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())?
    } else {
        HashMap::new()
    };

    // insert in HashMap
    map.insert(key.to_string(), value.to_string());

    // write back to file
    fs::write(path, serde_json::to_string_pretty(&map).unwrap()).map_err(|e| e.to_string())?;

    Ok(())
}

pub fn get_secret(key: &str) -> Result<Option<String>, String> {
    let path = Path::new(SECRET_FILE);

    if !path.exists() {
        return Ok(None);
    }

    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let map: HashMap<String, String> = serde_json::from_str(&data).map_err(|e| e.to_string())?;

    Ok(map.get(key).cloned())
}

pub fn delete_secret(key: &str) -> Result<Option<String>, String> {
    let path = Path::new(SECRET_FILE);

    if !path.exists() {
        return Ok(None);
    }

    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut map: HashMap<String, String> =
        serde_json::from_str(&data).map_err(|e| e.to_string())?;

    // Remove and capture value
    let removed = map.remove(key);

    // Write updated map back
    fs::write(
        path,
        serde_json::to_string_pretty(&map).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(removed)
}
