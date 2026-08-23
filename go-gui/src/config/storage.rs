use std::fs;
use std::path::PathBuf;

use crate::config::models::AppConfig;

const CONFIG_FILE_NAME: &str = "config.json";
const APP_DIR_NAME: &str = "go-gui";

/// Resolves the file path where `config.json` should be stored.
pub fn get_config_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        let dir = PathBuf::from(xdg).join(APP_DIR_NAME);
        let _ = fs::create_dir_all(&dir);
        return dir.join(CONFIG_FILE_NAME);
    }

    if let Ok(home) = std::env::var("HOME") {
        let dir = PathBuf::from(home).join(".config").join(APP_DIR_NAME);
        let _ = fs::create_dir_all(&dir);
        return dir.join(CONFIG_FILE_NAME);
    }

    PathBuf::from(CONFIG_FILE_NAME)
}

/// Loads the application configuration from disk, falling back to defaults if not found.
pub fn load_config() -> AppConfig {
    let path = get_config_path();
    if path.exists() {
        if let Ok(contents) = fs::read_to_string(&path) {
            if let Ok(config) = serde_json::from_str::<AppConfig>(&contents) {
                return config;
            }
        }
    }

    // Local fallback check
    let local_path = PathBuf::from(CONFIG_FILE_NAME);
    if local_path.exists() {
        if let Ok(contents) = fs::read_to_string(&local_path) {
            if let Ok(config) = serde_json::from_str::<AppConfig>(&contents) {
                return config;
            }
        }
    }

    let default_config = AppConfig::default();
    let _ = save_config(&default_config);
    default_config
}

/// Saves the application configuration to disk.
pub fn save_config(config: &AppConfig) -> Result<(), String> {
    let path = get_config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;

    fs::write(&path, json).map_err(|e| format!("Failed to write config file to {:?}: {e}", path))
}
