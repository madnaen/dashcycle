use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn default_layout() -> String {
    "single".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: String,
    pub theme: String,
    pub target_monitor_name: Option<String>,
    pub auto_start: bool,
    pub start_minimized: bool,
    pub auto_open_display: bool,
    #[serde(default = "default_layout")]
    pub display_layout: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: "id".to_string(),
            theme: "dark".to_string(),
            target_monitor_name: None,
            auto_start: false,
            start_minimized: false,
            auto_open_display: true,
            display_layout: "single".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub duration_seconds: u64,
    pub auto_refresh: bool,
    pub enabled: bool,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: String,
    pub settings: AppSettings,
    pub playlist: Vec<PlaylistItem>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: "1.0.0".to_string(),
            settings: AppSettings::default(),
            playlist: vec![],
        }
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("Failed to resolve app config dir: {e}"))?;
    if !dir.exists() {
        fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    Ok(dir.join("config.json"))
}

pub fn load_config_from_disk(app: &AppHandle) -> Result<AppConfig, String> {
    let path = config_path(app)?;
    if !path.exists() {
        let default_cfg = AppConfig::default();
        save_config_to_disk(app, &default_cfg)?;
        return Ok(default_cfg);
    }
    let raw = fs::read_to_string(&path).map_err(|e| format!("Failed to read config: {e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("Failed to parse config: {e}"))
}

pub fn save_config_to_disk(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    let raw = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(&path, raw).map_err(|e| format!("Failed to write config: {e}"))
}
