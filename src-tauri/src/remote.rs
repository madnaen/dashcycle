use include_dir::{include_dir, Dir};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use tauri::{AppHandle, Emitter};

use crate::config::{save_config_to_disk, AppConfig};
use crate::scheduler::{PlaybackStatus, SharedScheduler};

static DIST_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../dist");

#[tauri::command]
pub fn get_local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}

fn mime_type(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".js") || path.ends_with(".mjs") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".woff2") {
        "font/woff2"
    } else if path.ends_with(".ttf") {
        "font/ttf"
    } else if path.ends_with(".json") {
        "application/json"
    } else {
        "application/octet-stream"
    }
}

fn write_response(stream: &mut std::net::TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let hdr = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nAccess-Control-Allow-Origin: *\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(body);
}

pub fn spawn_remote_server(app: AppHandle, state: SharedScheduler) {
    std::thread::spawn(move || {
        let listener = match TcpListener::bind("0.0.0.0:4321") {
            Ok(l) => l,
            Err(_) => return,
        };
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let enabled = {
                let s = state.clone();
                tauri::async_runtime::block_on(async move { s.lock().await.config.settings.remote_enabled })
            };
            if !enabled {
                write_response(
                    &mut stream,
                    "403 Forbidden",
                    "text/plain; charset=utf-8",
                    b"Web Remote is disabled in dashcycle Settings.",
                );
                continue;
            }
            let mut buf = [0u8; 65536];
            let n = match stream.read(&mut buf) {
                Ok(n) if n > 0 => n,
                _ => continue,
            };
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            let mut parts = first_line.split_whitespace();
            let method = parts.next().unwrap_or("");
            let raw_path = parts.next().unwrap_or("/");
            let clean_path = raw_path.split('?').next().unwrap_or("/");

            if method == "GET" && clean_path == "/api/snapshots" {
                let state_c = state.clone();
                let json = tauri::async_runtime::block_on(async move {
                    let inner = state_c.lock().await;
                    let mut map = HashMap::new();
                    for (sid, rt) in &inner.runtimes {
                        let status = match rt.status {
                            PlaybackStatus::Playing => "playing",
                            _ => "paused",
                        };
                        let cur_item_id = inner
                            .config
                            .screens
                            .iter()
                            .find(|s| &s.id == sid)
                            .and_then(|s| s.playlist.iter().filter(|i| i.enabled).nth(rt.current_index))
                            .map(|i| i.id.clone());
                        map.insert(
                            sid.clone(),
                            serde_json::json!({
                                "screen_id": sid,
                                "status": status,
                                "current_index": rt.current_index,
                                "current_item_id": cur_item_id,
                                "remaining_seconds": rt.remaining_seconds,
                                "display_open": true,
                            }),
                        );
                    }
                    serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string())
                });
                write_response(&mut stream, "200 OK", "application/json", json.as_bytes());
            } else if method == "POST" && clean_path == "/api/rpc" {
                let body_str = req.split("\r\n\r\n").nth(1).unwrap_or("").trim().to_string();
                let app_c = app.clone();
                let state_c = state.clone();
                let resp_json = tauri::async_runtime::block_on(async move {
                    let v: serde_json::Value = serde_json::from_str(&body_str).unwrap_or_default();
                    let cmd = v.get("cmd").and_then(|x| x.as_str()).unwrap_or("");
                    let args = v.get("args").cloned().unwrap_or_default();
                    let sid = args
                        .get("screenId")
                        .and_then(|x| x.as_str())
                        .unwrap_or("screen-1")
                        .to_string();

                    let mut inner = state_c.lock().await;
                    match cmd {
                        "get_config" => {
                            if inner.config.screens.is_empty() && !inner.config.playlist.is_empty() {
                                let pl = inner.config.playlist.clone();
                                let mon = inner.config.settings.target_monitor_name.clone();
                                let lay = inner.config.settings.display_layout.clone();
                                inner.config.screens.push(crate::config::ScreenConfig {
                                    id: "screen-1".to_string(),
                                    name: "TV 1".to_string(),
                                    target_monitor_name: mon,
                                    display_layout: lay,
                                    playlist: pl,
                                });
                            }
                            serde_json::to_string(&inner.config).unwrap_or_default()
                        }
                        "get_rotation_states" => {
                            let mut map = HashMap::new();
                            for (sid_k, rt) in &inner.runtimes {
                                let status = match rt.status {
                                    PlaybackStatus::Playing => "playing",
                                    _ => "paused",
                                };
                                let cur_item_id = inner
                                    .config
                                    .screens
                                    .iter()
                                    .find(|s| &s.id == sid_k)
                                    .and_then(|s| s.playlist.iter().filter(|i| i.enabled).nth(rt.current_index))
                                    .map(|i| i.id.clone());
                                map.insert(
                                    sid_k.clone(),
                                    serde_json::json!({
                                        "screen_id": sid_k,
                                        "status": status,
                                        "current_index": rt.current_index,
                                        "current_item_id": cur_item_id,
                                        "remaining_seconds": rt.remaining_seconds,
                                        "display_open": true,
                                    }),
                                );
                            }
                            serde_json::to_string(&map).unwrap_or_else(|_| "{}".to_string())
                        }
                        "save_config" => {
                            if let Some(cfg_val) = args.get("newConfig").or_else(|| args.get("config")) {
                                if let Ok(new_cfg) = serde_json::from_value::<AppConfig>(cfg_val.clone()) {
                                    inner.config = new_cfg.clone();
                                    let _ = save_config_to_disk(&app_c, &new_cfg);
                                    crate::monitor::apply_qr_to_all_displays(
                                        &app_c,
                                        new_cfg.settings.remote_enabled && new_cfg.settings.show_qr_on_tv,
                                        new_cfg.settings.remote_port,
                                        &new_cfg.settings.qr_position,
                                        new_cfg.settings.qr_scale,
                                    );
                                    let _ = app_c.emit("config-updated", &new_cfg);
                                }
                            }
                            "null".to_string()
                        }
                        "list_monitors" => {
                            let mons = crate::monitor::list_monitors(app_c.clone()).unwrap_or_default();
                            serde_json::to_string(&mons).unwrap_or_else(|_| "[]".to_string())
                        }
                        "get_local_ip" => {
                            serde_json::to_string(&get_local_ip()).unwrap_or_else(|_| "null".to_string())
                        }
                        "get_host_stats" => {
                            serde_json::to_string(&crate::collect_host_stats()).unwrap_or_else(|_| "null".to_string())
                        }
                        "system_power_action" => {
                            let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("shutdown");
                            match crate::power::execute_power_action(action) {
                                Ok(_) => "null".to_string(),
                                Err(e) => {
                                    eprintln!("[remote] system_power_action failed: {}", e);
                                    "null".to_string()
                                }
                            }
                        }
                        "play_rotation" => {
                            if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                rt.status = PlaybackStatus::Playing;
                            }
                            "null".to_string()
                        }
                        "pause_rotation" | "stop_rotation" => {
                            if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                rt.status = PlaybackStatus::Paused;
                            }
                            "null".to_string()
                        }
                        "force_refresh" => {
                            crate::monitor::reload_display(&app_c, &sid);
                            "null".to_string()
                        }
                        "next_item" => {
                            if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                rt.remaining_seconds = 1;
                            }
                            "null".to_string()
                        }
                        "prev_item" => {
                            let len = inner
                                .config
                                .screens
                                .iter()
                                .find(|s| s.id == sid)
                                .map(|s| s.playlist.iter().filter(|i| i.enabled).count())
                                .unwrap_or(0);
                            if len > 0 {
                                if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                    rt.current_index = if rt.current_index == 0 {
                                        len - 1
                                    } else {
                                        rt.current_index - 1
                                    };
                                    rt.remaining_seconds = 1;
                                }
                            }
                            "null".to_string()
                        }
                        "jump_to_item" => {
                            let idx = args.get("index").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
                            if let Some(screen) = inner.config.screens.iter().find(|s| s.id == sid) {
                                let items: Vec<_> = screen.playlist.iter().filter(|i| i.enabled).collect();
                                if let Some(it) = items.get(idx) {
                                    let url = it.url.clone();
                                    let dur = it.duration_seconds.max(5);
                                    let zoom = it.zoom_percent;
                                    let css = it.custom_css.clone();
                                    let js = it.custom_js.clone();
                                    let lu = it.login_username.clone();
                                    let lp = it.login_password.clone();
                                    if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                        rt.current_index = idx;
                                        rt.remaining_seconds = dur;
                                    }
                                    crate::monitor::navigate_display(&app_c, &sid, &url, zoom, &css, &js, &lu, &lp);
                                }
                            }
                            "null".to_string()
                        }
                        "open_display_window" => {
                            let mon = args.get("monitorName").and_then(|x| x.as_str()).map(|s| s.to_string());
                            let layout = args.get("layout").and_then(|x| x.as_str()).map(|s| s.to_string());
                            let _ = crate::monitor::open_display_window(
                                app_c.clone(),
                                Some(sid),
                                mon,
                                None,
                                layout,
                                None,
                            );
                            "null".to_string()
                        }
                        "identify_monitors" => {
                            let _ = crate::monitor::identify_monitors(app_c.clone());
                            "null".to_string()
                        }
                        "close_display_window" => {
                            let _ = crate::monitor::close_display_window(app_c.clone(), Some(sid));
                            "null".to_string()
                        }
                        _ => "null".to_string(),
                    }
                });
                write_response(&mut stream, "200 OK", "application/json", resp_json.as_bytes());
            } else if method == "GET" {
                let rel = if clean_path == "/" {
                    "index.html"
                } else {
                    clean_path.trim_start_matches('/')
                };
                if let Some(file) = DIST_DIR.get_file(rel).or_else(|| DIST_DIR.get_file("index.html")) {
                    let ct = if DIST_DIR.get_file(rel).is_some() {
                        mime_type(rel)
                    } else {
                        "text/html; charset=utf-8"
                    };
                    write_response(&mut stream, "200 OK", ct, file.contents());
                } else {
                    write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
                }
            } else {
                write_response(&mut stream, "404 Not Found", "text/plain", b"Not Found");
            }
        }
    });
}
