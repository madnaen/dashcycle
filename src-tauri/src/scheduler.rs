use crate::config::{AppConfig, PlaylistItem, ScreenConfig};
use crate::monitor::{navigate_display, reload_display, screen_window_label};
use serde::Serialize;
use std::collections::HashMap;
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
    pub screen_id: String,
    pub status: PlaybackStatus,
    pub current_index: usize,
    pub current_item_id: Option<String>,
    pub remaining_seconds: u64,
    pub display_open: bool,
}

#[derive(Debug, Clone)]
pub struct ScreenRuntime {
    pub status: PlaybackStatus,
    pub current_index: usize,
    pub remaining_seconds: u64,
}

pub struct SchedulerInner {
    pub runtimes: HashMap<String, ScreenRuntime>,
    pub config: AppConfig,
    pub _keep_awake: Option<keepawake::KeepAwake>,
}

pub type SharedScheduler = Arc<Mutex<SchedulerInner>>;

fn enabled_items(screen: &ScreenConfig) -> Vec<&PlaylistItem> {
    screen.playlist.iter().filter(|i| i.enabled).collect()
}

pub fn sync_keep_awake(inner: &mut SchedulerInner) {
    let any_playing = inner
        .runtimes
        .values()
        .any(|r| r.status == PlaybackStatus::Playing);
    if any_playing {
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

fn build_snapshot(app: &AppHandle, inner: &SchedulerInner, screen_id: &str) -> RotationSnapshot {
    let rt = inner.runtimes.get(screen_id);
    let status = rt
        .map(|r| r.status.clone())
        .unwrap_or(PlaybackStatus::Paused);
    let current_index = rt.map(|r| r.current_index).unwrap_or(0);
    let remaining_seconds = rt.map(|r| r.remaining_seconds).unwrap_or(0);

    let current_item_id = inner
        .config
        .screens
        .iter()
        .find(|s| s.id == screen_id)
        .and_then(|s| enabled_items(s).get(current_index).map(|i| i.id.clone()));

    let win_label = screen_window_label(screen_id);
    let display_open = app.get_window(&win_label).is_some();

    RotationSnapshot {
        screen_id: screen_id.to_string(),
        status,
        current_index,
        current_item_id,
        remaining_seconds,
        display_open,
    }
}

fn build_all_snapshots(app: &AppHandle, inner: &SchedulerInner) -> HashMap<String, RotationSnapshot> {
    inner
        .config
        .screens
        .iter()
        .map(|s| (s.id.clone(), build_snapshot(app, inner, &s.id)))
        .collect()
}

fn emit_all(app: &AppHandle, inner: &SchedulerInner) {
    let snaps = build_all_snapshots(app, inner);
    let _ = app.emit("rotation-tick", snaps);
}

pub fn spawn_scheduler(app: AppHandle, state: SharedScheduler) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = interval(Duration::from_secs(1));
        loop {
            ticker.tick().await;
            let mut inner = state.lock().await;
            let mut any_changed = false;

            let screens_clone = inner.config.screens.clone();
            for screen in &screens_clone {
                let items = enabled_items(screen);
                if items.is_empty() {
                    continue;
                }
                let rt = inner
                    .runtimes
                    .entry(screen.id.clone())
                    .or_insert(ScreenRuntime {
                        status: PlaybackStatus::Paused,
                        current_index: 0,
                        remaining_seconds: items[0].duration_seconds.max(5),
                    });

                if rt.status == PlaybackStatus::Playing {
                    any_changed = true;
                    if rt.remaining_seconds > 1 {
                        rt.remaining_seconds -= 1;
                    } else {
                        let next_idx = (rt.current_index + 1) % items.len();
                        let next_url = items[next_idx].url.clone();
                        let next_dur = items[next_idx].duration_seconds.max(5);
                        rt.current_index = next_idx;
                        rt.remaining_seconds = next_dur;
                        navigate_display(&app, &screen.id, &next_url);
                    }
                }
            }

            if any_changed {
                emit_all(&app, &inner);
            }
        }
    });
}

#[tauri::command]
pub async fn get_rotation_states(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
) -> Result<HashMap<String, RotationSnapshot>, String> {
    let inner = state.lock().await;
    Ok(build_all_snapshots(&app, &inner))
}

#[tauri::command]
pub async fn play_rotation(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    screen_id: Option<String>,
) -> Result<HashMap<String, RotationSnapshot>, String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let mut inner = state.lock().await;
    let target = inner
        .config
        .screens
        .iter()
        .find(|s| s.id == sid)
        .and_then(|s| {
            let items = enabled_items(s);
            let idx = inner.runtimes.get(&sid).map(|r| r.current_index).unwrap_or(0);
            items
                .get(idx)
                .or_else(|| items.first())
                .map(|item| (item.url.clone(), item.duration_seconds.max(5)))
        });

    let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
        status: PlaybackStatus::Playing,
        current_index: 0,
        remaining_seconds: 1800,
    });
    rt.status = PlaybackStatus::Playing;
    if let Some((url, dur)) = target {
        if rt.remaining_seconds == 0 {
            rt.remaining_seconds = dur;
        }
        navigate_display(&app, &sid, &url);
    }
    sync_keep_awake(&mut inner);
    let snaps = build_all_snapshots(&app, &inner);
    emit_all(&app, &inner);
    Ok(snaps)
}

#[tauri::command]
pub async fn pause_rotation(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    screen_id: Option<String>,
) -> Result<HashMap<String, RotationSnapshot>, String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let mut inner = state.lock().await;
    if let Some(rt) = inner.runtimes.get_mut(&sid) {
        rt.status = PlaybackStatus::Paused;
    }
    sync_keep_awake(&mut inner);
    let snaps = build_all_snapshots(&app, &inner);
    emit_all(&app, &inner);
    Ok(snaps)
}

#[tauri::command]
pub async fn next_item(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    screen_id: Option<String>,
) -> Result<HashMap<String, RotationSnapshot>, String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let mut inner = state.lock().await;
    let next_target = inner.config.screens.iter().find(|s| s.id == sid).and_then(|s| {
        let items = enabled_items(s);
        if items.is_empty() {
            return None;
        }
        let cur = inner.runtimes.get(&sid).map(|r| r.current_index).unwrap_or(0);
        let next_idx = (cur + 1) % items.len();
        Some((
            next_idx,
            items[next_idx].url.clone(),
            items[next_idx].duration_seconds.max(5),
        ))
    });
    if let Some((next_idx, url, dur)) = next_target {
        let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
            status: PlaybackStatus::Paused,
            current_index: 0,
            remaining_seconds: dur,
        });
        rt.current_index = next_idx;
        rt.remaining_seconds = dur;
        navigate_display(&app, &sid, &url);
    }
    let snaps = build_all_snapshots(&app, &inner);
    emit_all(&app, &inner);
    Ok(snaps)
}

#[tauri::command]
pub async fn prev_item(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    screen_id: Option<String>,
) -> Result<HashMap<String, RotationSnapshot>, String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let mut inner = state.lock().await;
    let prev_target = inner.config.screens.iter().find(|s| s.id == sid).and_then(|s| {
        let items = enabled_items(s);
        if items.is_empty() {
            return None;
        }
        let cur = inner.runtimes.get(&sid).map(|r| r.current_index).unwrap_or(0);
        let prev_idx = if cur == 0 { items.len() - 1 } else { cur - 1 };
        Some((
            prev_idx,
            items[prev_idx].url.clone(),
            items[prev_idx].duration_seconds.max(5),
        ))
    });
    if let Some((prev_idx, url, dur)) = prev_target {
        let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
            status: PlaybackStatus::Paused,
            current_index: 0,
            remaining_seconds: dur,
        });
        rt.current_index = prev_idx;
        rt.remaining_seconds = dur;
        navigate_display(&app, &sid, &url);
    }
    let snaps = build_all_snapshots(&app, &inner);
    emit_all(&app, &inner);
    Ok(snaps)
}

#[tauri::command]
pub async fn jump_to_item(
    app: AppHandle,
    state: State<'_, SharedScheduler>,
    screen_id: Option<String>,
    item_id: String,
) -> Result<HashMap<String, RotationSnapshot>, String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let mut inner = state.lock().await;
    let target = inner.config.screens.iter().find(|s| s.id == sid).and_then(|s| {
        let items = enabled_items(s);
        items
            .iter()
            .enumerate()
            .find(|(_, i)| i.id == item_id)
            .map(|(idx, item)| (idx, item.url.clone(), item.duration_seconds.max(5)))
    });
    if let Some((idx, url, dur)) = target {
        let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
            status: PlaybackStatus::Paused,
            current_index: idx,
            remaining_seconds: dur,
        });
        rt.current_index = idx;
        rt.remaining_seconds = dur;
        navigate_display(&app, &sid, &url);
    }
    let snaps = build_all_snapshots(&app, &inner);
    emit_all(&app, &inner);
    Ok(snaps)
}

#[tauri::command]
pub async fn force_refresh(app: AppHandle, screen_id: Option<String>) -> Result<(), String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    reload_display(&app, &sid);
    Ok(())
}
