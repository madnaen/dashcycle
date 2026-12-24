mod config;
mod monitor;
mod power;
mod scheduler;
mod remote;

use config::{load_config_from_disk, save_config_to_disk, AppConfig};
use monitor::open_display_window;
use scheduler::{
    force_refresh, get_rotation_states, jump_to_item, next_item, pause_rotation, play_rotation,
    prev_item, spawn_scheduler, sync_keep_awake, PlaybackStatus, SchedulerInner, ScreenRuntime,
    SharedScheduler,
};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, State,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tokio::sync::Mutex;

#[tauri::command]
async fn get_config(state: State<'_, SharedScheduler>) -> Result<AppConfig, String> {
    let inner = state.lock().await;
    Ok(inner.config.clone())
}

#[tauri::command]
async fn save_config(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    new_config: AppConfig,
) -> Result<(), String> {
    save_config_to_disk(&app, &new_config)?;
    let remote_url = remote::effective_remote_url(
        new_config.settings.remote_relay_enabled,
        &new_config.settings.remote_relay_url,
        &new_config.settings.remote_device_id,
        new_config.settings.remote_port,
    );
    monitor::apply_qr_to_all_displays(
        &app,
        new_config.settings.remote_enabled && new_config.settings.show_qr_on_tv,
        &remote_url,
        &new_config.settings.qr_position,
        new_config.settings.qr_scale,
    );
    let mut inner = state.lock().await;
    inner.config = new_config;
    Ok(())
}

#[derive(serde::Serialize)]
pub struct HostStats {
    pub cpu_percent: f32,
    pub ram_used_gb: f64,
    pub ram_total_gb: f64,
    pub ram_percent: u8,
    pub uptime_seconds: u64,
}

pub fn collect_host_stats() -> HostStats {
    use sysinfo::System;
    let mut sys = System::new_all();
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    let total = sys.total_memory() as f64 / 1_073_741_824.0;
    let used = sys.used_memory() as f64 / 1_073_741_824.0;
    let ram_pct = if total > 0.0 {
        ((used / total) * 100.0).round().clamp(0.0, 100.0) as u8
    } else {
        0
    };
    HostStats {
        cpu_percent: sys.global_cpu_usage().round(),
        ram_used_gb: (used * 10.0).round() / 10.0,
        ram_total_gb: (total * 10.0).round() / 10.0,
        ram_percent: ram_pct,
        uptime_seconds: System::uptime(),
    }
}

#[tauri::command]
fn get_host_stats() -> HostStats {
    collect_host_stats()
}

#[tauri::command]
fn system_power_action(action: String) -> Result<(), String> {
    power::execute_power_action(&action)
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|e| format!("Failed to enable autostart: {e}"))?;
    } else {
        manager.disable().map_err(|e| format!("Failed to disable autostart: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .setup(|app| {
            let mut cfg = load_config_from_disk(app.handle()).unwrap_or_default();
            if cfg.settings.remote_device_id.trim().is_empty() {
                let ts = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let pid = std::process::id() as u128;
                let mix = (ts ^ (pid.wrapping_mul(0x9e3779b97f4a7c15))) & 0xffffffff_ffff;
                cfg.settings.remote_device_id = format!("dc-{:012x}", mix);
                let _ = save_config_to_disk(app.handle(), &cfg);
            }
            let mut runtimes = HashMap::new();

            for screen in &cfg.screens {
                let first_enabled = screen.playlist.iter().find(|i| i.enabled);
                let initial_duration = first_enabled.map(|i| i.duration_seconds).unwrap_or(1800);
                let auto_play = cfg.settings.auto_open_display && first_enabled.is_some();

                if auto_play {
                    let urls: Vec<String> = screen
                        .playlist
                        .iter()
                        .filter(|i| i.enabled)
                        .map(|i| i.url.clone())
                        .collect();
                    let _ = open_display_window(
                        app.handle().clone(),
                        Some(screen.id.clone()),
                        screen.target_monitor_name.clone(),
                        first_enabled.map(|i| i.url.clone()),
                        Some(screen.display_layout.clone()),
                        Some(urls),
                    );
                }

                runtimes.insert(
                    screen.id.clone(),
                    ScreenRuntime {
                        status: if auto_play {
                            PlaybackStatus::Playing
                        } else {
                            PlaybackStatus::Paused
                        },
                        current_index: 0,
                        remaining_seconds: initial_duration,
                    },
                );
            }

            let mut inner = SchedulerInner {
                runtimes,
                config: cfg,
                _keep_awake: None,
            };
            sync_keep_awake(&mut inner);
            let shared: SharedScheduler = Arc::new(Mutex::new(inner));

            app.manage(shared.clone());
            remote::spawn_remote_server(app.handle().clone(), shared.clone());
            remote::spawn_relay_client(app.handle().clone(), shared.clone());
            spawn_scheduler(app.handle().clone(), shared);

            // System Tray
            let show_i = MenuItem::with_id(app, "show", "Show Dashboard", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit dashcycle", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new().menu(&menu);
            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            if let Some(main_win) = app.get_webview_window("main") {
                let win_clone = main_win.clone();
                main_win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            set_autostart,
            quit_app,
            remote::get_local_ip,
            monitor::list_monitors,
            monitor::open_display_window,
            monitor::close_display_window,
            monitor::open_login_window,
            monitor::identify_monitors,
            get_rotation_states,
            play_rotation,
            pause_rotation,
            next_item,
            prev_item,
            jump_to_item,
            force_refresh,
            get_host_stats,
            system_power_action,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
