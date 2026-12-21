use std::io::{Read, Write};
use std::net::TcpListener;
use tauri::AppHandle;

use crate::scheduler::{PlaybackStatus, SharedScheduler};

const REMOTE_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1"/>
<title>dashcycle Remote</title>
<style>
  :root{--bg:#090d0b;--card:#101714;--border:#1d2b24;--text:#e6f4ec;--muted:#8aa696;--primary:#10b981;--primary-fg:#052e1e}
  *{box-sizing:border-box}
  body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:var(--bg);color:var(--text);min-height:100vh;padding:16px;display:flex;justify-content:center}
  .wrap{width:100%;max-width:420px;display:flex;flex-direction:column;gap:12px}
  .hdr{display:flex;align-items:center;justify-content:space-between;padding:4px 2px}
  .brand{display:flex;align-items:center;gap:8px;font-weight:700;font-size:15px}
  .dot{width:26px;height:26px;border-radius:8px;background:var(--primary);color:var(--primary-fg);display:grid;place-items:center;font-weight:800;font-size:14px}
  .badge{font-size:11px;font-weight:700;padding:3px 10px;border-radius:999px;background:var(--card);border:1px solid var(--border);color:var(--muted)}
  .badge.live{background:rgba(16,185,129,.16);border-color:rgba(16,185,129,.4);color:var(--primary)}
  .card{background:var(--card);border:1px solid var(--border);border-radius:16px;padding:16px}
  .np{background:linear-gradient(160deg,rgba(16,185,129,.14),var(--card) 60%)}
  .lbl{font-size:11px;text-transform:uppercase;letter-spacing:.08em;color:var(--muted);margin-bottom:6px}
  .title{font-size:18px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .url{font-size:12px;font-family:ui-monospace,monospace;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:2px}
  .timer{font-size:34px;font-weight:800;font-family:ui-monospace,monospace;margin-top:16px;letter-spacing:.04em}
  .controls{display:flex;align-items:center;justify-content:center;gap:12px;margin-top:16px}
  button{border:1px solid var(--border);background:#15201b;color:var(--text);border-radius:999px;height:44px;width:44px;display:grid;place-items:center;cursor:pointer;font-size:14px;font-weight:600;transition:transform .1s}
  button.play{width:auto;padding:0 24px;background:var(--primary);color:var(--primary-fg);border-color:var(--primary)}
  button:active{transform:scale(.95)}
  .list{display:flex;flex-direction:column;gap:6px;max-height:42vh;overflow-y:auto}
  .item{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:10px 12px;border-radius:10px;border:1px solid transparent;background:rgba(255,255,255,.02);cursor:pointer;text-align:left;width:100%;height:auto}
  .item.active{border-color:rgba(16,185,129,.45);background:rgba(16,185,129,.08)}
  .item-t{font-size:13px;font-weight:600;color:var(--text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .item-u{font-size:11px;font-family:ui-monospace,monospace;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .row-hdr{display:flex;align-items:center;justify-content:space-between;margin-bottom:8px}
  .btn-sm{height:28px;width:auto;padding:0 10px;font-size:12px;border-radius:8px}
  .del{height:28px;width:28px;font-size:12px;border-radius:8px;color:#f87171;flex-shrink:0}
  .form{display:none;flex-direction:column;gap:8px;margin-bottom:10px;padding:10px;border-radius:10px;background:rgba(255,255,255,.03);border:1px solid var(--border)}
  .form.open{display:flex}
  input{width:100%;padding:8px 10px;border-radius:8px;border:1px solid var(--border);background:var(--bg);color:var(--text);font-size:13px;outline:none}
</style>
</head>
<body>
  <div class="wrap">
    <div class="hdr">
      <div class="brand"><div class="dot">D</div>dashcycle</div>
      <span id="badge" class="badge">PAUSED</span>
    </div>
    <div class="card np">
      <div class="lbl">Now Playing</div>
      <div id="title" class="title">—</div>
      <div id="url" class="url">—</div>
      <div id="timer" class="timer">00:00</div>
      <div class="controls">
        <button onclick="cmd('prev')" title="Prev">⏮</button>
        <button id="playBtn" class="play" onclick="togglePlay()">Play</button>
        <button onclick="cmd('next')" title="Next">⏭</button>
        <button onclick="cmd('refresh')" title="Refresh">↻</button>
      </div>
    </div>
    <div class="card">
      <div class="row-hdr">
        <div class="lbl" style="margin:0">Playlist</div>
        <button class="btn-sm" onclick="toggleForm()">+ Add URL</button>
      </div>
      <form id="addForm" class="form" onsubmit="addItem(event)">
        <input id="fTitle" placeholder="Title (optional)"/>
        <input id="fUrl" placeholder="URL (e.g. grafana.internal)" required/>
        <input id="fMin" type="number" min="1" value="30" placeholder="Minutes"/>
        <button type="submit" class="play btn-sm" style="width:100%;height:34px">Save</button>
      </form>
      <div id="list" class="list"></div>
    </div>
  </div>
  <script>
    let isPlaying = false;
    function fmt(s){const m=Math.floor(s/60),r=s%60;return String(m).padStart(2,'0')+':'+String(r).padStart(2,'0');}
    function toggleForm(){document.getElementById('addForm').classList.toggle('open');}
    async function sync(){
      try{
        const r = await fetch('/api/state');
        if(!r.ok) return;
        const d = await r.json();
        isPlaying = d.status === 'playing';
        const b = document.getElementById('badge');
        b.textContent = isPlaying ? 'LIVE' : 'PAUSED';
        b.className = 'badge' + (isPlaying ? ' live' : '');
        document.getElementById('playBtn').textContent = isPlaying ? 'Pause' : 'Play';
        document.getElementById('title').textContent = d.current_title || '—';
        document.getElementById('url').textContent = d.current_url || '—';
        document.getElementById('timer').textContent = fmt(d.remaining_seconds || 0);
        const list = document.getElementById('list');
        list.innerHTML = (d.playlist || []).map((it, i) =>
          `<div style="display:flex;align-items:center;gap:6px"><button class="item ${it.active?'active':''}" onclick="jump('${it.id}')"><div style="min-width:0;flex:1"><div class="item-t">${i+1}. ${it.title}</div><div class="item-u">${it.url}</div></div></button><button class="del" onclick="delItem('${it.id}')" title="Delete">✕</button></div>`
        ).join('');
      }catch(e){}
    }
    async function cmd(a){ await fetch('/api/'+a,{method:'POST'}); setTimeout(sync, 150); }
    async function togglePlay(){ await cmd(isPlaying ? 'pause' : 'play'); }
    async function jump(id){ await fetch('/api/jump?id='+encodeURIComponent(id),{method:'POST'}); setTimeout(sync, 150); }
    async function delItem(id){ await fetch('/api/delete?id='+encodeURIComponent(id),{method:'POST'}); setTimeout(sync, 150); }
    async function addItem(e){
      e.preventDefault();
      const title = document.getElementById('fTitle').value;
      const url = document.getElementById('fUrl').value;
      const minutes = parseInt(document.getElementById('fMin').value || '30', 10);
      await fetch('/api/add',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({title,url,minutes})});
      document.getElementById('fTitle').value='';
      document.getElementById('fUrl').value='';
      toggleForm();
      setTimeout(sync, 150);
    }
    sync();
    setInterval(sync, 2000);
  </script>
</body>
</html>"#;

#[tauri::command]
pub fn get_local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

pub fn spawn_remote_server(app: AppHandle, state: SharedScheduler) {
    std::thread::spawn(move || {
        let port = tauri::async_runtime::block_on(async {
            let guard = state.lock().await;
            if guard.config.settings.remote_enabled {
                Some(guard.config.settings.remote_port)
            } else {
                None
            }
        });
        let Some(port) = port else {
            return;
        };
        let Ok(listener) = TcpListener::bind(("0.0.0.0", port)) else {
            return;
        };
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 1024];
            let Ok(n) = stream.read(&mut buf) else {
                continue;
            };
            let req = String::from_utf8_lossy(&buf[..n]);
            let first_line = req.lines().next().unwrap_or("");
            if first_line.starts_with("GET / ") {
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
                    REMOTE_HTML.len(),
                    REMOTE_HTML
                );
                let _ = stream.write_all(resp.as_bytes());
            } else if first_line.starts_with("GET /api/state") {
                let state_c = state.clone();
                let json = tauri::async_runtime::block_on(async move {
                    let inner = state_c.lock().await;
                    let screen = inner.config.screens.first();
                    let sid = screen.map(|s| s.id.as_str()).unwrap_or("screen-1");
                    let rt = inner.runtimes.get(sid);
                    let status = match rt.map(|r| &r.status) {
                        Some(PlaybackStatus::Playing) => "playing",
                        _ => "paused",
                    };
                    let remaining = rt.map(|r| r.remaining_seconds).unwrap_or(0);
                    let cur_idx = rt.map(|r| r.current_index).unwrap_or(0);
                    let items: Vec<_> = screen
                        .map(|s| s.playlist.iter().filter(|i| i.enabled).collect())
                        .unwrap_or_default();
                    let active_item = items.get(cur_idx).or_else(|| items.first());
                    let playlist_json: Vec<serde_json::Value> = items
                        .iter()
                        .enumerate()
                        .map(|(i, it)| {
                            serde_json::json!({
                                "id": it.id,
                                "title": it.title,
                                "url": it.url,
                                "active": i == cur_idx
                            })
                        })
                        .collect();
                    serde_json::json!({
                        "status": status,
                        "remaining_seconds": remaining,
                        "current_title": active_item.map(|i| i.title.as_str()).unwrap_or(""),
                        "current_url": active_item.map(|i| i.url.as_str()).unwrap_or(""),
                        "playlist": playlist_json
                    })
                    .to_string()
                });
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    json.len(),
                    json
                );
                let _ = stream.write_all(resp.as_bytes());
            } else if first_line.starts_with("POST /api/") {
                let path = first_line
                    .trim_start_matches("POST /api/")
                    .split_whitespace()
                    .next()
                    .unwrap_or("");
                let body_str = req.split("\r\n\r\n").nth(1).unwrap_or("").trim().to_string();
                let app_c = app.clone();
                let state_c = state.clone();
                let path_s = path.to_string();
                tauri::async_runtime::spawn(async move {
                    let mut inner = state_c.lock().await;
                    let sid = inner
                        .config
                        .screens
                        .first()
                        .map(|s| s.id.clone())
                        .unwrap_or_else(|| "screen-1".to_string());
                    if path_s == "add" {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body_str) {
                            let raw_url = v.get("url").and_then(|x| x.as_str()).unwrap_or("").trim();
                            if !raw_url.is_empty() {
                                let norm_url = if raw_url.starts_with("http://") || raw_url.starts_with("https://") {
                                    raw_url.to_string()
                                } else {
                                    format!("https://{raw_url}")
                                };
                                let raw_title = v.get("title").and_then(|x| x.as_str()).unwrap_or("").trim();
                                let title = if raw_title.is_empty() {
                                    tauri::Url::parse(&norm_url)
                                        .ok()
                                        .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
                                        .unwrap_or_else(|| raw_url.to_string())
                                } else {
                                    raw_title.to_string()
                                };
                                let mins = v.get("minutes").and_then(|x| x.as_u64()).unwrap_or(30).max(1);
                                if let Some(screen) = inner.config.screens.first_mut() {
                                    let order = screen.playlist.len();
                                    screen.playlist.push(crate::config::PlaylistItem {
                                        id: format!("item-{}", chrono::Utc::now().timestamp_millis()),
                                        title,
                                        url: norm_url,
                                        duration_seconds: mins * 60,
                                        auto_refresh: false,
                                        enabled: true,
                                        order,
                                        zoom_percent: 100,
                                        custom_css: String::new(),
                                        custom_js: String::new(),
                                        login_username: String::new(),
                                        login_password: String::new(),
                                    });
                                    let _ = crate::config::save_config_to_disk(&app_c, &inner.config);
                                }
                            }
                        }
                    } else if let Some(del_id) = path_s.strip_prefix("delete?id=") {
                        if let Some(screen) = inner.config.screens.first_mut() {
                            screen.playlist.retain(|i| i.id != del_id);
                            let _ = crate::config::save_config_to_disk(&app_c, &inner.config);
                        }
                    } else if path_s == "refresh" {
                        crate::monitor::reload_display(&app_c, &sid);
                    } else if path_s == "pause" {
                        if let Some(rt) = inner.runtimes.get_mut(&sid) {
                            rt.status = PlaybackStatus::Paused;
                        }
                    } else if path_s == "play" {
                        if let Some(rt) = inner.runtimes.get_mut(&sid) {
                            rt.status = PlaybackStatus::Playing;
                        }
                    } else if path_s == "next" {
                        if let Some(rt) = inner.runtimes.get_mut(&sid) {
                            rt.remaining_seconds = 1;
                        }
                    } else if path_s == "prev" {
                        let len = inner
                            .config
                            .screens
                            .first()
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
                    } else if let Some(id) = path_s.strip_prefix("jump?id=") {
                        if let Some(screen) = inner.config.screens.first() {
                            let items: Vec<_> =
                                screen.playlist.iter().filter(|i| i.enabled).collect();
                            if let Some(idx) = items.iter().position(|i| i.id == id) {
                                let url = items[idx].url.clone();
                                let dur = items[idx].duration_seconds.max(5);
                                let zoom = items[idx].zoom_percent;
                                let css = items[idx].custom_css.clone();
                                let js = items[idx].custom_js.clone();
                                let lu = items[idx].login_username.clone();
                                let lp = items[idx].login_password.clone();
                                if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                    rt.current_index = idx;
                                    rt.remaining_seconds = dur;
                                }
                                crate::monitor::navigate_display(&app_c, &sid, &url, zoom, &css, &js, &lu, &lp);
                            }
                        }
                    }
                });
                let resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
                let _ = stream.write_all(resp.as_bytes());
            } else {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            }
        }
    });
}
