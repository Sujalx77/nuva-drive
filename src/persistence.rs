use crate::providers::google_drive::GoogleDriveConfig;
use crate::providers::telegram::TelegramConfig;
use std::fs;
use std::path::PathBuf;

/// Returns the local per-user config directory for Nuva Drive.
/// Credentials stay strictly on this device and are never committed to Git.
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata).join("NuvaDrive");
    }
    #[cfg(not(target_os = "windows"))]
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("nuva-drive");
    }
    PathBuf::from(".nuva-drive")
}

pub fn config_file_path() -> PathBuf {
    config_dir().join("config.env")
}

pub fn load_telegram_config() -> TelegramConfig {
    let mut cfg = TelegramConfig::default();
    let Ok(content) = fs::read_to_string(config_file_path()) else {
        return cfg;
    };
    for line in content.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let val = v.trim().to_string();
        match k.trim() {
            "API_ID" => cfg.api_id = val,
            "API_HASH" => cfg.api_hash = val,
            "PHONE" => cfg.phone = val,
            _ => {}
        }
    }
    cfg
}

pub fn save_telegram_config(cfg: &TelegramConfig) -> Result<PathBuf, String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    let path = config_file_path();
    let content = format!(
        "API_ID={}\nAPI_HASH={}\nPHONE={}\n",
        cfg.api_id.trim(),
        cfg.api_hash.trim(),
        cfg.phone.trim()
    );
    fs::write(&path, content).map_err(|e| format!("Failed to write config file: {e}"))?;
    Ok(path)
}

pub fn gdrive_config_file_path() -> PathBuf {
    config_dir().join("gdrive.env")
}

pub fn load_google_drive_config() -> GoogleDriveConfig {
    let mut cfg = GoogleDriveConfig::default();
    let Ok(content) = fs::read_to_string(gdrive_config_file_path()) else {
        return cfg;
    };
    for line in content.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let val = v.trim().to_string();
        match k.trim() {
            "CLIENT_ID" => cfg.client_id = val,
            "CLIENT_SECRET" => cfg.client_secret = val,
            _ => {}
        }
    }
    cfg
}

pub fn save_google_drive_config(cfg: &GoogleDriveConfig) -> Result<PathBuf, String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    let path = gdrive_config_file_path();
    let content = format!(
        "CLIENT_ID={}\nCLIENT_SECRET={}\n",
        cfg.client_id.trim(),
        cfg.client_secret.trim()
    );
    fs::write(&path, content).map_err(|e| format!("Failed to write Google Drive config: {e}"))?;
    Ok(path)
}
