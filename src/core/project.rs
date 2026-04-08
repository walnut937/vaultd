use std::path::Path;

pub fn ensure_project_exists() -> Result<(), String> {
    let vault = Path::new(".vaultd");

    if vault.exists() {
        Ok(())
    } else {
        Err("Not a vault project. Run init to initialize the project".to_string())
    }
}
