use std::io::{Read, Write};
use std::net::TcpListener;
use tauri::AppHandle;

use crate::scheduler::{SharedScheduler};

const REMOTE_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>dashcycle Remote</title>
<style>
  body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#09110d;color:#e6f4ec;display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:100vh;padding:16px;box-sizing:border-box}
  .card{width:100%;max-width:340px;background:#101c16;border:1px solid #1e3328;border-radius:16px;padding:20px;box-shadow:0 12px 32px rgba(0,0,0,.4)}
  h1{margin:0 0 4px;font-size:18px;font-weight:600}
  p{margin:0 0 18px;font-size:12px;color:#8aa696}
  .grid{display:grid;grid-template-columns:1fr 1fr;gap:10px}
  button{background:#16281f;color:#e6f4ec;border:1px solid #264234;border-radius:12px;padding:14px;font-size:14px;font-weight:500;cursor:pointer}
  button.primary{background:#10b981;color:#052e1e;border-color:#10b981;font-weight:600;grid-column:span 2}
  button:active{transform:scale(.97)}
  #msg{margin-top:12px;font-size:12px;color:#10b981;text-align:center;min-height:16px}
</style>
</head>
<body>
  <div class="card">
    <h1>dashcycle Remote</h1>
    <p>LAN Control</p>
    <div class="grid">
      <button class="primary" onclick="cmd('play')">Play</button>
      <button onclick="cmd('pause')">Pause</button>
      <button onclick="cmd('refresh')">Refresh</button>
      <button onclick="cmd('prev')">Prev</button>
      <button onclick="cmd('next')">Next</button>
    </div>
    <div id="msg"></div>
  </div>
  <script>
    async function cmd(action){
      const r = await fetch('/api/' + action, {method:'POST'});
      document.getElementById('msg').textContent = r.ok ? ('Sent: ' + action) : 'Error';
    }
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
            } else if first_line.starts_with("POST /api/") {
                let action = first_line
                    .trim_start_matches("POST /api/")
                    .split_whitespace()
                    .next()
                    .unwrap_or("");
                let app_c = app.clone();
                let state_c = state.clone();
                let action_s = action.to_string();
                tauri::async_runtime::spawn(async move {
                    let mut inner = state_c.lock().await;
                    let sid = inner
                        .config
                        .screens
                        .first()
                        .map(|s| s.id.clone())
                        .unwrap_or_else(|| "screen-1".to_string());
                    match action_s.as_str() {
                        "refresh" => crate::monitor::reload_display(&app_c, &sid),
                        "pause" => {
                            if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                rt.status = crate::scheduler::PlaybackStatus::Paused;
                            }
                        }
                        "play" => {
                            if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                rt.status = crate::scheduler::PlaybackStatus::Playing;
                            }
                        }
                        "next" => {
                            if let Some(rt) = inner.runtimes.get_mut(&sid) {
                                rt.remaining_seconds = 1;
                            }
                        }
                        _ => {}
                    }
                    let _ = &mut inner;
                });
                let resp = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok";
                let _ = stream.write_all(resp.as_bytes());
            } else {
                let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
            }
        }
    });
}
