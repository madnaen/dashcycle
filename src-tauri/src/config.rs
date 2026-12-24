use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

fn default_layout() -> String {
    "single".to_string()
}

fn default_zoom() -> u16 {
    100
}

fn default_start_hour() -> String {
    "08:00".to_string()
}

fn default_end_hour() -> String {
    "17:00".to_string()
}

fn default_remote_port() -> u16 {
    4321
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
    #[serde(default)]
    pub active_hours_enabled: bool,
    #[serde(default = "default_start_hour")]
    pub active_hours_start: String,
    #[serde(default = "default_end_hour")]
    pub active_hours_end: String,
    #[serde(default)]
    pub watchdog_enabled: bool,
    #[serde(default)]
    pub remote_enabled: bool,
    #[serde(default)]
    pub remote_compact: bool,
    #[serde(default = "default_remote_port")]
    pub remote_port: u16,
    #[serde(default = "default_true")]
    pub remote_relay_enabled: bool,
    #[serde(default = "default_remote_relay_url")]
    pub remote_relay_url: String,
    #[serde(default)]
    pub remote_device_id: String,
    #[serde(default)]
    pub pin_lock_enabled: bool,
    #[serde(default)]
    pub pin_code: String,
    #[serde(default)]
    pub developer_mode: bool,
    #[serde(default)]
    pub show_qr_on_tv: bool,
    #[serde(default = "default_qr_position")]
    pub qr_position: String,
    #[serde(default = "default_qr_scale")]
    pub qr_scale: u16,
    #[serde(default)]
    pub power_schedule_enabled: bool,
    #[serde(default = "default_power_off_time")]
    pub power_off_time: String,
    #[serde(default = "default_power_off_action")]
    pub power_off_action: String,
    #[serde(default)]
    pub power_on_enabled: bool,
    #[serde(default = "default_power_on_time")]
    pub power_on_time: String,
}

fn default_qr_position() -> String {
    "bottom-right".to_string()
}

fn default_qr_scale() -> u16 {
    100
}

fn default_true() -> bool {
    true
}

fn default_remote_relay_url() -> String {
    "https://dashcycle-relay.mgmp-basasunda.workers.dev".to_string()
}

fn default_power_off_time() -> String {
    "18:00".to_string()
}

fn default_power_off_action() -> String {
    "shutdown".to_string()
}

fn default_power_on_time() -> String {
    "07:00".to_string()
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
            active_hours_enabled: false,
            active_hours_start: default_start_hour(),
            active_hours_end: default_end_hour(),
            watchdog_enabled: false,
            remote_enabled: false,
            remote_compact: false,
            remote_port: default_remote_port(),
            remote_relay_enabled: true,
            remote_relay_url: default_remote_relay_url(),
            remote_device_id: String::new(),
            pin_lock_enabled: false,
            pin_code: String::new(),
            developer_mode: false,
            show_qr_on_tv: false,
            qr_position: default_qr_position(),
            qr_scale: default_qr_scale(),
            power_schedule_enabled: false,
            power_off_time: default_power_off_time(),
            power_off_action: default_power_off_action(),
            power_on_enabled: false,
            power_on_time: default_power_on_time(),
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
    #[serde(default = "default_zoom")]
    pub zoom_percent: u16,
    #[serde(default)]
    pub custom_css: String,
    #[serde(default)]
    pub custom_js: String,
    #[serde(default)]
    pub login_username: String,
    #[serde(default)]
    pub login_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenConfig {
    pub id: String,
    pub name: String,
    pub target_monitor_name: Option<String>,
    #[serde(default = "default_layout")]
    pub display_layout: String,
    #[serde(default)]
    pub playlist: Vec<PlaylistItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: String,
    pub settings: AppSettings,
    #[serde(default)]
    pub playlist: Vec<PlaylistItem>,
    #[serde(default)]
    pub screens: Vec<ScreenConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: "0.5.0".to_string(),
            settings: AppSettings::default(),
            playlist: vec![],
            screens: vec![ScreenConfig {
                id: "screen-1".to_string(),
                name: "TV 1".to_string(),
                target_monitor_name: None,
                display_layout: "single".to_string(),
                playlist: vec![],
            }],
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
    let mut cfg: AppConfig =
        serde_json::from_str(&raw).map_err(|e| format!("Failed to parse config: {e}"))?;
    if cfg.screens.is_empty() {
        cfg.screens.push(ScreenConfig {
            id: "screen-1".to_string(),
            name: "TV 1".to_string(),
            target_monitor_name: cfg.settings.target_monitor_name.clone(),
            display_layout: cfg.settings.display_layout.clone(),
            playlist: cfg.playlist.clone(),
        });
    }
    Ok(cfg)
}

pub fn save_config_to_disk(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app)?;
    let raw = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(&path, raw).map_err(|e| format!("Failed to write config: {e}"))
}
