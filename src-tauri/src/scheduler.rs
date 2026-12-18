use crate::config::{AppConfig, PlaylistItem};
use crate::monitor::{navigate_display, reload_display, DISPLAY_WINDOW_LABEL};
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::sync::Mutex;
use tokio::time::{interval, Duration};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackStatus {
    Playing,
    Paused,
}

#[derive(Debug, Clone, Serialize)]
pub struct RotationSnapshot {
    pub status: PlaybackStatus,
    pub current_index: usize,
    pub current_item_id: Option<String>,
    pub remaining_seconds: u64,
    pub display_open: bool,
}

pub struct SchedulerInner {
    pub status: PlaybackStatus,
    pub current_index: usize,
    pub remaining_seconds: u64,
    pub config: AppConfig,
    pub _keep_awake: Option<keepawake::KeepAwake>,
}

fn sync_keep_awake(inner: &mut SchedulerInner) {
    if inner.status == PlaybackStatus::Playing {
        if inner._keep_awake.is_none() {
            inner._keep_awake = keepawake::Builder::default()
                .display(true)
                .idle(true)
                .reason("dashcycle is actively rotating dashboards")
                .app_name("dashcycle")
                .create()
                .ok();
        }
    } else {
        inner._keep_awake = None;
    }
}

pub type SharedScheduler = Arc<Mutex<SchedulerInner>>;

fn enabled_items(config: &AppConfig) -> Vec<&PlaylistItem> {
    config.playlist.iter().filter(|i| i.enabled).collect()
}

fn build_snapshot(app: &AppHandle, inner: &SchedulerInner) -> RotationSnapshot {
    let items = enabled_items(&inner.config);
    let current_item_id = items.get(inner.current_index).map(|i| i.id.clone());
    let display_open = app.get_webview_window(DISPLAY_WINDOW_LABEL).is_some();

    RotationSnapshot {
        status: inner.status.clone(),
        current_index: inner.current_index,
        current_item_id,
        remaining_seconds: inner.remaining_seconds,
        display_open,
    }
}

fn emit_snapshot(app: &AppHandle, inner: &SchedulerInner) {
    let snap = build_snapshot(app, inner);
    let _ = app.emit("rotation-tick", snap);
}

pub fn spawn_scheduler(app: AppHandle, state: SharedScheduler) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = interval(Duration::from_secs(1));
        loop {
            ticker.tick().await;
            let mut inner = state.lock().await;
            if inner.status == PlaybackStatus::Playing {
                let items = enabled_items(&inner.config);
                if !items.is_empty() {
                    if inner.remaining_seconds > 1 {
                        inner.remaining_seconds -= 1;
                    } else {
                        let next_idx = (inner.current_index + 1) % items.len();
                        let next_url = items[next_idx].url.clone();
                        let next_dur = items[next_idx].duration_seconds.max(5);
                        inner.current_index = next_idx;
                        inner.remaining_seconds = next_dur;
                        navigate_display(&app, &next_url);
                    }
                }
                emit_snapshot(&app, &inner);
            }
        }
    });
}

#[tauri::command]
pub async fn get_rotation_state(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
) -> Result<RotationSnapshot, String> {
    let inner = state.lock().await;
    Ok(build_snapshot(&app, &inner))
}

#[tauri::command]
pub async fn play_rotation(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
) -> Result<RotationSnapshot, String> {
    let mut inner = state.lock().await;
    inner.status = PlaybackStatus::Playing;
    sync_keep_awake(&mut inner);
    let target = {
        let items = enabled_items(&inner.config);
        items
            .get(inner.current_index)
            .map(|item| (item.url.clone(), item.duration_seconds.max(5)))
    };
    if let Some((url, dur)) = target {
        if inner.remaining_seconds == 0 {
            inner.remaining_seconds = dur;
        }
        navigate_display(&app, &url);
    }
    let snap = build_snapshot(&app, &inner);
    emit_snapshot(&app, &inner);
    Ok(snap)
}

#[tauri::command]
pub async fn pause_rotation(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
) -> Result<RotationSnapshot, String> {
    let mut inner = state.lock().await;
    inner.status = PlaybackStatus::Paused;
    sync_keep_awake(&mut inner);
    let snap = build_snapshot(&app, &inner);
    emit_snapshot(&app, &inner);
    Ok(snap)
}

#[tauri::command]
pub async fn next_item(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
) -> Result<RotationSnapshot, String> {
    let mut inner = state.lock().await;
    let items = enabled_items(&inner.config);
    if !items.is_empty() {
        let next_idx = (inner.current_index + 1) % items.len();
        let next_url = items[next_idx].url.clone();
        let next_dur = items[next_idx].duration_seconds.max(5);
        inner.current_index = next_idx;
        inner.remaining_seconds = next_dur;
        navigate_display(&app, &next_url);
    }
    let snap = build_snapshot(&app, &inner);
    emit_snapshot(&app, &inner);
    Ok(snap)
}

#[tauri::command]
pub async fn prev_item(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
) -> Result<RotationSnapshot, String> {
    let mut inner = state.lock().await;
    let items = enabled_items(&inner.config);
    if !items.is_empty() {
        let prev_idx = if inner.current_index == 0 {
            items.len() - 1
        } else {
            inner.current_index - 1
        };
        let prev_url = items[prev_idx].url.clone();
        let prev_dur = items[prev_idx].duration_seconds.max(5);
        inner.current_index = prev_idx;
        inner.remaining_seconds = prev_dur;
        navigate_display(&app, &prev_url);
    }
    let snap = build_snapshot(&app, &inner);
    emit_snapshot(&app, &inner);
    Ok(snap)
}

#[tauri::command]
pub async fn jump_to_item(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    item_id: String,
) -> Result<RotationSnapshot, String> {
    let mut inner = state.lock().await;
    let items = enabled_items(&inner.config);
    if let Some((idx, item)) = items.iter().enumerate().find(|(_, i)| i.id == item_id) {
        let url = item.url.clone();
        let dur = item.duration_seconds.max(5);
        inner.current_index = idx;
        inner.remaining_seconds = dur;
        navigate_display(&app, &url);
    }
    let snap = build_snapshot(&app, &inner);
    emit_snapshot(&app, &inner);
    Ok(snap)
}

#[tauri::command]
pub async fn force_refresh(app: AppHandle) -> Result<(), String> {
    reload_display(&app);
    Ok(())
}
