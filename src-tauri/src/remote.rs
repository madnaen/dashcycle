use std::io::{Read, Write};
use std::net::TcpListener;
use tauri::{AppHandle, Emitter};

use crate::config::{save_config_to_disk, AppConfig};
use crate::scheduler::{PlaybackStatus, SharedScheduler};

#[tauri::command]
pub fn get_local_ip() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}

const REMOTE_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1"/>
<title>dashcycle Remote</title>
<style>
  :root{--bg:#090d0b;--card:#101714;--border:#1d2b24;--text:#e6f4ec;--muted:#8aa696;--primary:#10b981;--primary-fg:#052e1e;--danger:#f87171}
  *{box-sizing:border-box}
  body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:var(--bg);color:var(--text);min-height:100vh;padding:14px;display:flex;justify-content:center}
  .wrap{width:100%;max-width:480px;display:flex;flex-direction:column;gap:12px;padding-bottom:32px}
  .hdr{display:flex;align-items:center;justify-content:space-between;padding:2px}
  .brand{display:flex;align-items:center;gap:8px;font-weight:700;font-size:15px}
  .dot{width:26px;height:26px;border-radius:8px;background:var(--primary);color:var(--primary-fg);display:grid;place-items:center;font-weight:800;font-size:14px}
  .badge{font-size:11px;font-weight:700;padding:3px 10px;border-radius:999px;background:var(--card);border:1px solid var(--border);color:var(--muted)}
  .badge.live{background:rgba(16,185,129,.16);border-color:rgba(16,185,129,.4);color:var(--primary)}
  .tabs{display:grid;grid-template-columns:1fr 1fr;gap:6px;background:var(--card);padding:4px;border-radius:12px;border:1px solid var(--border)}
  .tab{height:34px;border:none;border-radius:8px;background:transparent;color:var(--muted);font-weight:600;font-size:13px;cursor:pointer;width:100%}
  .tab.active{background:#17241e;color:var(--text)}
  .card{background:var(--card);border:1px solid var(--border);border-radius:16px;padding:14px}
  .np{background:linear-gradient(160deg,rgba(16,185,129,.14),var(--card) 60%)}
  .lbl{font-size:11px;text-transform:uppercase;letter-spacing:.08em;color:var(--muted);margin-bottom:6px}
  .title{font-size:17px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .url{font-size:12px;font-family:ui-monospace,monospace;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-top:2px}
  .timer{font-size:32px;font-weight:800;font-family:ui-monospace,monospace;margin-top:12px;letter-spacing:.04em}
  .controls{display:flex;align-items:center;justify-content:center;gap:10px;margin-top:14px}
  button{border:1px solid var(--border);background:#15201b;color:var(--text);border-radius:999px;height:40px;width:40px;display:inline-grid;place-items:center;cursor:pointer;font-size:13px;font-weight:600;transition:transform .1s}
  button.play{width:auto;padding:0 20px;background:var(--primary);color:var(--primary-fg);border-color:var(--primary)}
  button:active{transform:scale(.96)}
  .btn-sm{height:30px;width:auto;padding:0 11px;font-size:12px;border-radius:8px;display:inline-flex;align-items:center;gap:5px}
  .btn-full{width:100%;height:36px;border-radius:10px;font-size:13px}
  .del{height:28px;width:28px;font-size:12px;border-radius:8px;color:var(--danger);flex-shrink:0}
  .list{display:flex;flex-direction:column;gap:6px;max-height:40vh;overflow-y:auto}
  .item{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:9px 11px;border-radius:10px;border:1px solid transparent;background:rgba(255,255,255,.02);cursor:pointer;text-align:left;width:100%;height:auto}
  .item.active{border-color:rgba(16,185,129,.45);background:rgba(16,185,129,.08)}
  .item-t{font-size:13px;font-weight:600;color:var(--text);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .item-u{font-size:11px;font-family:ui-monospace,monospace;color:var(--muted);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
  .row-hdr{display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:8px}
  .form{display:none;flex-direction:column;gap:8px;margin-bottom:10px;padding:10px;border-radius:10px;background:rgba(255,255,255,.03);border:1px solid var(--border)}
  .form.open{display:flex}
  input,select{width:100%;padding:8px 10px;border-radius:8px;border:1px solid var(--border);background:var(--bg);color:var(--text);font-size:13px;outline:none}
  .grid2{display:grid;grid-template-columns:1fr 1fr;gap:8px}
  .srow{display:flex;align-items:center;justify-content:space-between;gap:12px;padding:10px 0;border-bottom:1px solid var(--border)}
  .srow:last-child{border-bottom:none}
  .stitle{font-size:13px;font-weight:600}
  .sdesc{font-size:11px;color:var(--muted);margin-top:2px}
  input[type=checkbox]{width:18px;height:18px;accent-color:var(--primary);flex-shrink:0}
  .hidden{display:none!important}
  .toast{position:fixed;bottom:16px;left:50%;transform:translateX(-50%);background:#17241e;border:1px solid var(--primary);color:var(--text);padding:8px 14px;border-radius:10px;font-size:12px;font-weight:600;z-index:50}
</style>
</head>
<body>
  <div class="wrap">
    <div class="hdr">
      <div class="brand"><div class="dot">D</div>dashcycle</div>
      <span id="badge" class="badge">PAUSED</span>
    </div>

    <div class="tabs">
      <button id="tabPlayer" class="tab active" onclick="switchTab('player')">Player</button>
      <button id="tabSettings" class="tab" onclick="switchTab('settings')">Settings</button>
    </div>

    <div id="viewPlayer" class="wrap" style="padding:0">
      <div class="card">
        <div class="row-hdr" style="margin-bottom:0">
          <select id="screenSel" onchange="changeScreen()" style="flex:1"></select>
          <button class="btn-sm" onclick="cmd('open-display')">Open TV</button>
          <button class="btn-sm" onclick="cmd('identify')">Identify</button>
        </div>
      </div>

      <div class="card np">
        <div class="lbl">Now Playing</div>
        <div id="title" class="title">—</div>
        <div id="url" class="url">—</div>
        <div id="timer" class="timer">00:00</div>
        <div class="controls">
          <button onclick="cmd('prev')" title="Prev">⏮</button>
          <button id="playBtn" class="play" onclick="togglePlay()">Play</button>
          <button onclick="cmd('stop')" title="Stop">⏹</button>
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
          <div class="grid2">
            <input id="fMin" type="number" min="1" value="30" placeholder="Minutes"/>
            <input id="fZoom" type="number" min="50" max="200" step="10" value="100" placeholder="Zoom %"/>
          </div>
          <div class="grid2">
            <input id="fUser" placeholder="Auto-Login User (optional)"/>
            <input id="fPass" type="password" placeholder="Auto-Login Pass (optional)"/>
          </div>
          <button type="submit" class="play btn-full">Save URL</button>
        </form>
        <div id="list" class="list"></div>
      </div>
    </div>

    <div id="viewSettings" class="wrap hidden" style="padding:0">
      <div class="card">
        <div class="lbl">Display &amp; Schedule</div>
        <div class="srow">
          <div><div class="stitle">Display Layout</div><div class="sdesc">Single, Dual, or Split screen</div></div>
          <select id="sLayout" style="width:120px">
            <option value="single">Single</option>
            <option value="dual">Dual</option>
            <option value="split">Split</option>
          </select>
        </div>
        <div class="srow">
          <div><div class="stitle">Active Hours</div><div class="sdesc">Auto-pause outside schedule</div></div>
          <input id="sActiveHours" type="checkbox"/>
        </div>
        <div class="grid2" style="padding:8px 0">
          <input id="sStart" type="time" value="08:00"/>
          <input id="sEnd" type="time" value="18:00"/>
        </div>
      </div>

      <div class="card">
        <div class="lbl">System &amp; Kiosk</div>
        <div class="srow">
          <div><div class="stitle">Watchdog</div><div class="sdesc">Auto-skip unreachable URLs</div></div>
          <input id="sWatchdog" type="checkbox"/>
        </div>
        <div class="srow">
          <div><div class="stitle">Show Remote QR on TV</div><div class="sdesc">Overlay QR in TV bottom-right</div></div>
          <input id="sQrTv" type="checkbox"/>
        </div>
        <div class="srow">
          <div><div class="stitle">Keep Awake</div><div class="sdesc">Prevent display sleep</div></div>
          <input id="sKeepAwake" type="checkbox"/>
        </div>
        <div class="srow">
          <div><div class="stitle">Developer Mode</div><div class="sdesc">Enable custom CSS/JS per URL</div></div>
          <input id="sDevMode" type="checkbox"/>
        </div>
        <div class="srow">
          <div><div class="stitle">PIN Lock</div><div class="sdesc">4-digit Settings lock</div></div>
          <input id="sPin" placeholder="Off (4 digits)" maxlength="4" style="width:110px;text-align:center"/>
        </div>
        <button class="play btn-full" style="margin-top:12px" onclick="saveSettings()">Save Settings</button>
      </div>
    </div>
  </div>
  <div id="toast" class="toast hidden">Saved</div>

  <script>
    let isPlaying = false;
    let activeScreen = '';
    let fullConfig = null;
    function fmt(s){const m=Math.floor(s/60),r=s%60;return String(m).padStart(2,'0')+':'+String(r).padStart(2,'0');}
    function toggleForm(){document.getElementById('addForm').classList.toggle('open');}
    function toast(msg){const t=document.getElementById('toast');t.textContent=msg;t.classList.remove('hidden');setTimeout(()=>t.classList.add('hidden'),2000);}
    function switchTab(t){
      document.getElementById('tabPlayer').className='tab'+(t==='player'?' active':'');
      document.getElementById('tabSettings').className='tab'+(t==='settings'?' active':'');
      document.getElementById('viewPlayer').classList.toggle('hidden',t!=='player');
      document.getElementById('viewSettings').classList.toggle('hidden',t!=='settings');
      if(t==='settings') loadConfig();
    }
    async function loadConfig(){
      try{
        const r = await fetch('/api/config');
        if(!r.ok) return;
        fullConfig = await r.json();
        const sel = document.getElementById('screenSel');
        if(!activeScreen && fullConfig.screens.length) activeScreen = fullConfig.screens[0].id;
        sel.innerHTML = fullConfig.screens.map(s=>`<option value="${s.id}" ${s.id===activeScreen?'selected':''}>${s.name}</option>`).join('');
        const st = fullConfig.settings;
        document.getElementById('sLayout').value = st.display_layout || 'single';
        document.getElementById('sActiveHours').checked = !!st.active_hours_enabled;
        document.getElementById('sStart').value = st.active_hours_start || '08:00';
        document.getElementById('sEnd').value = st.active_hours_end || '18:00';
        document.getElementById('sWatchdog').checked = !!st.watchdog_enabled;
        document.getElementById('sQrTv').checked = !!st.show_qr_on_tv;
        document.getElementById('sKeepAwake').checked = !!st.keep_awake;
        document.getElementById('sDevMode').checked = !!st.developer_mode;
        document.getElementById('sPin').value = st.pin_code || '';
      }catch(e){}
    }
    function changeScreen(){
      activeScreen = document.getElementById('screenSel').value;
      sync();
    }
    async function saveSettings(){
      if(!fullConfig) await loadConfig();
      if(!fullConfig) return;
      fullConfig.settings.display_layout = document.getElementById('sLayout').value;
      fullConfig.settings.active_hours_enabled = document.getElementById('sActiveHours').checked;
      fullConfig.settings.active_hours_start = document.getElementById('sStart').value;
      fullConfig.settings.active_hours_end = document.getElementById('sEnd').value;
      fullConfig.settings.watchdog_enabled = document.getElementById('sWatchdog').checked;
      fullConfig.settings.show_qr_on_tv = document.getElementById('sQrTv').checked;
      fullConfig.settings.keep_awake = document.getElementById('sKeepAwake').checked;
      fullConfig.settings.developer_mode = document.getElementById('sDevMode').checked;
      const pin = document.getElementById('sPin').value.trim();
      fullConfig.settings.pin_code = pin.length === 4 ? pin : null;
      await fetch('/api/config',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(fullConfig)});
      toast('Settings saved');
    }
    async function sync(){
      try{
        const q = activeScreen ? '?screen='+encodeURIComponent(activeScreen) : '';
        const r = await fetch('/api/state'+q);
        if(!r.ok) return;
        const d = await r.json();
        isPlaying = d.status === 'playing';
        const b = document.getElementById('badge');
        b.textContent = isPlaying ? 'LIVE' : 'PAUSED';
        b.className = 'badge' + (isPlaying ? ' live' : '');
        document.getElementById('playBtn').textContent = isPlaying ? 'Pause' : 'Play';
        document.getElementById('title').textContent = d.current_title || 'No active item';
        document.getElementById('url').textContent = d.current_url || '—';
        document.getElementById('timer').textContent = fmt(d.remaining_seconds || 0);
        const list = document.getElementById('list');
        list.innerHTML = '';
        (d.playlist || []).forEach(it => {
          const row = document.createElement('div');
          row.className = 'item' + (it.active ? ' active' : '');
          row.innerHTML = '<div style="min-width:0;flex:1" onclick="jump(\''+it.id+'\')"><div class="item-t"></div><div class="item-u"></div></div><button class="del" onclick="delItem(\''+it.id+'\')" title="Delete">✕</button>';
          row.querySelector('.item-t').textContent = it.title;
          row.querySelector('.item-u').textContent = it.url;
          list.appendChild(row);
        });
      }catch(e){}
    }
    async function cmd(a){
      const q = activeScreen ? '?screen='+encodeURIComponent(activeScreen) : '';
      await fetch('/api/'+a+q,{method:'POST'});
      setTimeout(sync, 150);
    }
    function togglePlay(){ cmd(isPlaying ? 'pause' : 'play'); }
    async function jump(id){
      const q = '&screen='+encodeURIComponent(activeScreen);
      await fetch('/api/jump?id='+encodeURIComponent(id)+q,{method:'POST'});
      setTimeout(sync, 150);
    }
    async function delItem(id){
      const q = '&screen='+encodeURIComponent(activeScreen);
      await fetch('/api/delete?id='+encodeURIComponent(id)+q,{method:'POST'});
      setTimeout(sync, 150);
    }
    async function addItem(e){
      e.preventDefault();
      const title = document.getElementById('fTitle').value;
      const url = document.getElementById('fUrl').value;
      const minutes = parseInt(document.getElementById('fMin').value || '30', 10);
      const zoom_percent = parseInt(document.getElementById('fZoom').value || '100', 10);
      const login_username = document.getElementById('fUser').value || null;
      const login_password = document.getElementById('fPass').value || null;
      await fetch('/api/add',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({screen_id:activeScreen,title,url,minutes,zoom_percent,login_username,login_password})});
      document.getElementById('fTitle').value='';
      document.getElementById('fUrl').value='';
      document.getElementById('fUser').value='';
      document.getElementById('fPass').value='';
      toggleForm();
      toast('URL added');
      setTimeout(sync, 150);
    }
    loadConfig().then(sync);
    setInterval(sync, 1000);
  </script>
</body>
</html>
"#;

fn extract_query_param<'a>(path: &'a str, key: &str) -> Option<&'a str> {
    let query = path.split('?').nth(1)?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(v);
            }
        }
    }
    None
}

pub fn spawn_remote_server(app: AppHandle, state: SharedScheduler) {
    std::thread::spawn(move || {
        let listener = match TcpListener::bind("0.0.0.0:14210") {
            Ok(l) => l,
            Err(_) => return,
        };
        for stream in listener.incoming().flatten() {
            let mut stream = stream;
            let mut buf = [0u8; 32768];
            let n = match stream.read(&mut buf) {
                Ok(n) if n > 0 => n,
                _ => continue,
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
            } else if first_line.starts_with("GET /api/config") {
                let state_c = state.clone();
                let json = tauri::async_runtime::block_on(async move {
                    let inner = state_c.lock().await;
                    serde_json::to_string(&inner.config).unwrap_or_else(|_| "{}".to_string())
                });
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                    json.len(),
                    json
                );
                let _ = stream.write_all(resp.as_bytes());
            } else if first_line.starts_with("GET /api/state") {
                let path = first_line.split_whitespace().nth(1).unwrap_or("");
                let req_sid = extract_query_param(path, "screen").map(|s| s.to_string());
                let state_c = state.clone();
                let json = tauri::async_runtime::block_on(async move {
                    let inner = state_c.lock().await;
                    let screen = req_sid
                        .as_deref()
                        .and_then(|id| inner.config.screens.iter().find(|s| s.id == id))
                        .or_else(|| inner.config.screens.first());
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
                    let req_sid = extract_query_param(&path_s, "screen").map(|s| s.to_string());
                    let sid = req_sid
                        .or_else(|| inner.config.screens.first().map(|s| s.id.clone()))
                        .unwrap_or_else(|| "screen-1".to_string());
                    let base_path = path_s.split('?').next().unwrap_or("");

                    if base_path == "config" {
                        if let Ok(new_cfg) = serde_json::from_str::<AppConfig>(&body_str) {
                            inner.config = new_cfg.clone();
                            let _ = save_config_to_disk(&app_c, &new_cfg);
                            let _ = app_c.emit("config-updated", &new_cfg);
                        }
                    } else if base_path == "open-display" {
                        let (mon_name, layout) = inner
                            .config
                            .screens
                            .iter()
                            .find(|s| s.id == sid)
                            .map(|s| (s.target_monitor_name.clone(), Some(s.display_layout.clone())))
                            .unwrap_or((None, None));
                        let _ = crate::monitor::open_display_window(
                            app_c.clone(),
                            Some(sid.clone()),
                            mon_name,
                            None,
                            layout,
                            None,
                        );
                    } else if base_path == "identify" {
                        let _ = crate::monitor::identify_monitors(app_c.clone());
                    } else if base_path == "add" {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&body_str) {
                            let target_sid = v
                                .get("screen_id")
                                .and_then(|x| x.as_str())
                                .filter(|s| !s.is_empty())
                                .unwrap_or(&sid)
                                .to_string();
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
                                let zoom = v.get("zoom_percent").and_then(|x| x.as_u64()).unwrap_or(100).clamp(50, 200) as u16;
                                let lu = v.get("login_username").and_then(|x| x.as_str()).map(|s| s.to_string());
                                let lp = v.get("login_password").and_then(|x| x.as_str()).map(|s| s.to_string());
                                let new_item = crate::config::PlaylistItem {
                                    id: format!("item-{}", chrono::Utc::now().timestamp_millis()),
                                    title,
                                    url: norm_url,
                                    duration_seconds: mins * 60,
                                    auto_refresh: false,
                                    enabled: true,
                                    order: 0,
                                    zoom_percent: zoom,
                                    custom_css: String::new(),
                                    custom_js: String::new(),
                                    login_username: lu.unwrap_or_default(),
                                    login_password: lp.unwrap_or_default(),
                                };
                                if let Some(screen) = inner.config.screens.iter_mut().find(|s| s.id == target_sid) {
                                    screen.playlist.push(new_item);
                                }
                                let cfg_clone = inner.config.clone();
                                let _ = save_config_to_disk(&app_c, &cfg_clone);
                                let _ = app_c.emit("config-updated", &cfg_clone);
                            }
                        }
                    } else if base_path == "delete" {
                        if let Some(id) = extract_query_param(&path_s, "id") {
                            if let Some(screen) = inner.config.screens.iter_mut().find(|s| s.id == sid) {
                                screen.playlist.retain(|i| i.id != id);
                            }
                            let cfg_clone = inner.config.clone();
                            let _ = save_config_to_disk(&app_c, &cfg_clone);
                            let _ = app_c.emit("config-updated", &cfg_clone);
                        }
                    } else if base_path == "play" {
                        if let Some(rt) = inner.runtimes.get_mut(&sid) {
                            rt.status = PlaybackStatus::Playing;
                        }
                    } else if base_path == "pause" || base_path == "stop" {
                        if let Some(rt) = inner.runtimes.get_mut(&sid) {
                            rt.status = PlaybackStatus::Paused;
                        }
                    } else if base_path == "refresh" {
                        crate::monitor::reload_display(&app_c, &sid);
                    } else if base_path == "next" {
                        if let Some(rt) = inner.runtimes.get_mut(&sid) {
                            rt.remaining_seconds = 1;
                        }
                    } else if base_path == "prev" {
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
                    } else if base_path == "jump" {
                        if let Some(id) = extract_query_param(&path_s, "id") {
                            if let Some(screen) = inner.config.screens.iter().find(|s| s.id == sid) {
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
