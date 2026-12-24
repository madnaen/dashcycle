use crate::config::{AppConfig, PlaylistItem, ScreenConfig};
use crate::monitor::{navigate_display, reload_display, screen_window_label};
use chrono::Local;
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

fn parse_hhmm(s: &str) -> Option<u32> {
    let mut parts = s.split(':');
    let h: u32 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    if h < 24 && m < 60 {
        Some(h * 60 + m)
    } else {
        None
    }
}

fn is_within_active_hours(start: &str, end: &str) -> bool {
    let (Some(s), Some(e)) = (parse_hhmm(start), parse_hhmm(end)) else {
        return true;
    };
    let now = chrono::Local::now();
    let cur = now.format("%H:%M").to_string();
    let cur_min = parse_hhmm(&cur).unwrap_or(0);
    if s <= e {
        cur_min >= s && cur_min < e
    } else {
        cur_min >= s || cur_min < e
    }
}

fn is_url_reachable(url: &str) -> bool {
    let Ok(parsed) = tauri::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let port = parsed.port_or_known_default().unwrap_or(80);
    let addr = format!("{}:{}", host, port);
    use std::net::{TcpStream, ToSocketAddrs};
    let Ok(mut addrs) = addr.to_socket_addrs() else {
        return false;
    };
    let Some(sock) = addrs.next() else {
        return false;
    };
    TcpStream::connect_timeout(&sock, Duration::from_millis(1200)).is_ok()
}

pub fn spawn_scheduler(app: AppHandle, state: SharedScheduler) {
    tauri::async_runtime::spawn(async move {
        let mut ticker = interval(Duration::from_secs(1));
        let mut was_outside_hours = false;
        let mut last_power_off_minute: Option<String> = None;
        loop {
            ticker.tick().await;
            let mut inner = state.lock().await;
            let mut any_changed = false;

            if inner.config.settings.power_schedule_enabled {
                let now_hhmm = Local::now().format("%H:%M").to_string();
                if now_hhmm == inner.config.settings.power_off_time.trim() {
                    if last_power_off_minute.as_deref() != Some(now_hhmm.as_str()) {
                        last_power_off_minute = Some(now_hhmm);
                        if inner.config.settings.power_on_enabled {
                            if let Err(e) = crate::power::schedule_next_wake(&inner.config.settings.power_on_time) {
                                eprintln!("[power] Auto-wake schedule failed: {}", e);
                            }
                        }
                        let action = inner.config.settings.power_off_action.clone();
                        if let Err(e) = crate::power::execute_power_action(&action) {
                            eprintln!("[power] Scheduled '{}' failed: {}", action, e);
                        }
                    }
                } else {
                    last_power_off_minute = None;
                }
            } else {
                last_power_off_minute = None;
            }

            if inner.config.settings.active_hours_enabled {
                let active = is_within_active_hours(
                    &inner.config.settings.active_hours_start,
                    &inner.config.settings.active_hours_end,
                );
                if !active {
                    if !was_outside_hours {
                        was_outside_hours = true;
                        let mut paused_any = false;
                        for (sid, rt) in inner.runtimes.iter_mut() {
                            if rt.status == PlaybackStatus::Playing {
                                rt.status = PlaybackStatus::Paused;
                                paused_any = true;
                                if let Some(win) = app.get_window(&screen_window_label(sid)) {
                                    let _ = win.close();
                                }
                            }
                        }
                        if paused_any {
                            sync_keep_awake(&mut inner);
                            emit_all(&app, &inner);
                        }
                    }
                } else {
                    was_outside_hours = false;
                }
            } else {
                was_outside_hours = false;
            }

            let watchdog = inner.config.settings.watchdog_enabled;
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
                        let mut next_idx = (rt.current_index + 1) % items.len();
                        if watchdog && items.len() > 1 {
                            for offset in 0..items.len() {
                                let cand = (rt.current_index + 1 + offset) % items.len();
                                if is_url_reachable(&items[cand].url) {
                                    next_idx = cand;
                                    break;
                                }
                            }
                        }
                        let next_url = items[next_idx].url.clone();
                        let next_dur = items[next_idx].duration_seconds.max(5);
                        let next_zoom = items[next_idx].zoom_percent;
                        let next_css = items[next_idx].custom_css.clone();
                        let next_js = items[next_idx].custom_js.clone();
                        let next_lu = items[next_idx].login_username.clone();
                        let next_lp = items[next_idx].login_password.clone();
                        rt.current_index = next_idx;
                        rt.remaining_seconds = next_dur;
                        navigate_display(&app, &screen.id, &next_url, next_zoom, &next_css, &next_js, &next_lu, &next_lp);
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
                .map(|item| (item.url.clone(), item.duration_seconds.max(5), item.zoom_percent, item.custom_css.clone(), item.custom_js.clone(), item.login_username.clone(), item.login_password.clone()))
        });

    let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
        status: PlaybackStatus::Playing,
        current_index: 0,
        remaining_seconds: 1800,
    });
    rt.status = PlaybackStatus::Playing;
    if let Some((url, dur, zoom, css, js, lu, lp)) = target {
        if rt.remaining_seconds == 0 {
            rt.remaining_seconds = dur;
        }
        navigate_display(&app, &sid, &url, zoom, &css, &js, &lu, &lp);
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
            items[next_idx].zoom_percent,
            items[next_idx].custom_css.clone(),
            items[next_idx].custom_js.clone(),
            items[next_idx].login_username.clone(),
            items[next_idx].login_password.clone(),
        ))
    });
    if let Some((next_idx, url, dur, zoom, css, js, lu, lp)) = next_target {
        let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
            status: PlaybackStatus::Paused,
            current_index: 0,
            remaining_seconds: dur,
        });
        rt.current_index = next_idx;
        rt.remaining_seconds = dur;
        navigate_display(&app, &sid, &url, zoom, &css, &js, &lu, &lp);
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
            items[prev_idx].zoom_percent,
            items[prev_idx].custom_css.clone(),
            items[prev_idx].custom_js.clone(),
            items[prev_idx].login_username.clone(),
            items[prev_idx].login_password.clone(),
        ))
    });
    if let Some((prev_idx, url, dur, zoom, css, js, lu, lp)) = prev_target {
        let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
            status: PlaybackStatus::Paused,
            current_index: 0,
            remaining_seconds: dur,
        });
        rt.current_index = prev_idx;
        rt.remaining_seconds = dur;
        navigate_display(&app, &sid, &url, zoom, &css, &js, &lu, &lp);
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
            .map(|(idx, item)| (idx, item.url.clone(), item.duration_seconds.max(5), item.zoom_percent, item.custom_css.clone(), item.custom_js.clone(), item.login_username.clone(), item.login_password.clone()))
    });
    if let Some((idx, url, dur, zoom, css, js, lu, lp)) = target {
        let rt = inner.runtimes.entry(sid.clone()).or_insert(ScreenRuntime {
            status: PlaybackStatus::Paused,
            current_index: idx,
            remaining_seconds: dur,
        });
        rt.current_index = idx;
        rt.remaining_seconds = dur;
        navigate_display(&app, &sid, &url, zoom, &css, &js, &lu, &lp);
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
