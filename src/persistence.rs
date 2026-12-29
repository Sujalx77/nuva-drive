use crate::providers::telegram::TelegramConfig;
use std::fs;
use std::path::PathBuf;

const KEYRING_SERVICE: &str = "com.sujalx77.nuva-drive";
const KEYRING_ACCOUNT_HASH: &str = "telegram_api_hash";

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

pub fn settings_file_path() -> PathBuf {
    config_dir().join("settings.env")
}

fn keyring_entry() -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT_HASH)
}

fn load_api_hash_from_keyring() -> Option<String> {
    keyring_entry().ok()?.get_password().ok().filter(|s| !s.trim().is_empty())
}

fn save_api_hash_to_keyring(hash: &str) -> Result<(), String> {
    let entry = keyring_entry().map_err(|e| format!("Keyring init failed: {e}"))?;
    entry
        .set_password(hash.trim())
        .map_err(|e| format!("Keyring save failed: {e}"))
}

/// Loads Telegram config, preferring OS Credential Manager / Keychain for `API_HASH` (S6).
/// Automatically migrates any legacy plaintext `API_HASH` from `config.env` into the keyring.
pub fn load_telegram_config() -> TelegramConfig {
    let mut cfg = TelegramConfig::default();
    let mut legacy_hash: Option<String> = None;
    if let Ok(content) = fs::read_to_string(config_file_path()) {
        for line in content.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let val = v.trim().to_string();
            match k.trim() {
                "API_ID" => cfg.api_id = val,
                "API_HASH" if !val.is_empty() => legacy_hash = Some(val),
                "PHONE" => cfg.phone = val,
                _ => {}
            }
        }
    }

    if let Some(secure_hash) = load_api_hash_from_keyring() {
        cfg.api_hash = secure_hash;
    } else if let Some(old_hash) = legacy_hash {
        cfg.api_hash = old_hash.clone();
        // Best-effort migration into OS Credential Manager and rewrite config.env without plaintext hash
        if save_api_hash_to_keyring(&old_hash).is_ok() {
            let _ = write_non_secret_config(&cfg);
        }
    }
    cfg
}

fn write_non_secret_config(cfg: &TelegramConfig) -> Result<PathBuf, String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    let path = config_file_path();
    let content = format!(
        "API_ID={}\nPHONE={}\n",
        cfg.api_id.trim(),
        cfg.phone.trim()
    );
    fs::write(&path, content).map_err(|e| format!("Failed to write config file: {e}"))?;
    Ok(path)
}

/// Stores `API_HASH` inside the OS Credential Manager (never plaintext in config.env).
pub fn save_telegram_config(cfg: &TelegramConfig) -> Result<PathBuf, String> {
    if !cfg.api_hash.trim().is_empty() {
        save_api_hash_to_keyring(cfg.api_hash.trim())?;
    }
    write_non_secret_config(cfg)
}

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub theme_mode: u8, // 0 = System, 1 = Light, 2 = Dark
    pub download_dir: String,
    pub auto_sync: bool,
    pub reveal_after_dl: bool,
    pub eco_mode: bool,
    pub show_search: bool,
    pub show_item_count: bool,
    pub show_filter_pills: bool,
    pub show_folders: bool,
    pub show_dropzone: bool,
    pub show_storage_bar: bool,
    pub show_credit: bool,
    pub folders_below_files: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let download_dir = {
            #[cfg(target_os = "windows")]
            {
                std::env::var("USERPROFILE")
                    .map(|h| format!("{h}\\Downloads"))
                    .unwrap_or_default()
            }
            #[cfg(not(target_os = "windows"))]
            {
                std::env::var("HOME")
                    .map(|h| format!("{h}/Downloads"))
                    .unwrap_or_default()
            }
        };
        Self {
            theme_mode: 1, // Light (Relay cream) default
            download_dir,
            auto_sync: true,
            reveal_after_dl: true,
            eco_mode: true,
            show_search: true,
            show_item_count: true,
            show_filter_pills: true,
            show_folders: false,
            show_dropzone: true,
            show_storage_bar: true,
            show_credit: true,
            folders_below_files: false,
        }
    }
}

pub fn load_app_settings() -> AppSettings {
    let mut s = AppSettings::default();
    let Ok(content) = fs::read_to_string(settings_file_path()) else {
        return s;
    };
    let parse_bool = |v: &str, default: bool| match v {
        "true" | "1" => true,
        "false" | "0" => false,
        _ => default,
    };
    for line in content.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let val = v.trim();
        match k.trim() {
            "THEME_MODE" => s.theme_mode = val.parse::<u8>().unwrap_or(1).min(2),
            "DOWNLOAD_DIR" => s.download_dir = val.to_string(),
            "AUTO_SYNC" => s.auto_sync = parse_bool(val, s.auto_sync),
            "REVEAL_AFTER_DL" => s.reveal_after_dl = parse_bool(val, s.reveal_after_dl),
            "ECO_MODE" => s.eco_mode = parse_bool(val, s.eco_mode),
            "SHOW_SEARCH" => s.show_search = parse_bool(val, s.show_search),
            "SHOW_ITEM_COUNT" => s.show_item_count = parse_bool(val, s.show_item_count),
            "SHOW_FILTER_PILLS" => s.show_filter_pills = parse_bool(val, s.show_filter_pills),
            "SHOW_FOLDERS" => s.show_folders = parse_bool(val, s.show_folders),
            "SHOW_DROPZONE" => s.show_dropzone = parse_bool(val, s.show_dropzone),
            "SHOW_STORAGE_BAR" => s.show_storage_bar = parse_bool(val, s.show_storage_bar),
            "SHOW_CREDIT" => s.show_credit = parse_bool(val, s.show_credit),
            "FOLDERS_BELOW_FILES" => s.folders_below_files = parse_bool(val, s.folders_below_files),
            _ => {}
        }
    }
    s
}

pub fn save_app_settings(s: &AppSettings) {
    let dir = config_dir();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let content = format!(
        "THEME_MODE={}\nDOWNLOAD_DIR={}\nAUTO_SYNC={}\nREVEAL_AFTER_DL={}\nECO_MODE={}\nSHOW_SEARCH={}\nSHOW_ITEM_COUNT={}\nSHOW_FILTER_PILLS={}\nSHOW_FOLDERS={}\nSHOW_DROPZONE={}\nSHOW_STORAGE_BAR={}\nSHOW_CREDIT={}\nFOLDERS_BELOW_FILES={}\n",
        s.theme_mode,
        s.download_dir.trim(),
        s.auto_sync,
        s.reveal_after_dl,
        s.eco_mode,
        s.show_search,
        s.show_item_count,
        s.show_filter_pills,
        s.show_folders,
        s.show_dropzone,
        s.show_storage_bar,
        s.show_credit,
        s.folders_below_files,
    );
    let _ = fs::write(settings_file_path(), content);
}
