mod config;
mod monitor;
mod scheduler;

use config::{load_config_from_disk, save_config_to_disk, AppConfig};
use scheduler::{
    force_refresh, get_rotation_state, jump_to_item, next_item, pause_rotation, play_rotation,
    prev_item, spawn_scheduler, PlaybackStatus, SchedulerInner, SharedScheduler,
};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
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
    let mut inner = state.lock().await;
    inner.config = new_config;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let cfg = load_config_from_disk(app.handle()).unwrap_or_default();
            let initial_duration = cfg
                .playlist
                .iter()
                .find(|i| i.enabled)
                .map(|i| i.duration_seconds)
                .unwrap_or(1800);

            let shared: SharedScheduler = Arc::new(Mutex::new(SchedulerInner {
                status: PlaybackStatus::Paused,
                current_index: 0,
                remaining_seconds: initial_duration,
                config: cfg,
            }));

            app.manage(shared.clone());
            spawn_scheduler(app.handle().clone(), shared);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            monitor::list_monitors,
            monitor::open_display_window,
            monitor::close_display_window,
            get_rotation_state,
            play_rotation,
            pause_rotation,
            next_item,
            prev_item,
            jump_to_item,
            force_refresh,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
