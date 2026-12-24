use serde::Serialize;
use tauri::{
    webview::WebviewBuilder, window::WindowBuilder, AppHandle, LogicalPosition, LogicalSize,
    Manager, WebviewUrl, WebviewWindowBuilder,
};

pub fn screen_window_label(screen_id: &str) -> String {
    format!("display-{screen_id}")
}

pub fn screen_slot_label(screen_id: &str, slot: usize) -> String {
    format!("display-{screen_id}-{slot}")
}

#[derive(Debug, Clone, Serialize)]
pub struct MonitorInfo {
    pub name: String,
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub is_primary: bool,
}

#[cfg(target_os = "macos")]
fn macos_display_labels() -> Vec<String> {
    let Ok(out) = std::process::Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
    else {
        return Vec::new();
    };
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(&out.stdout) else {
        return Vec::new();
    };
    let mut labels = Vec::new();
    if let Some(gpus) = json.get("SPDisplaysDataType").and_then(|v| v.as_array()) {
        for gpu in gpus {
            if let Some(ndrvs) = gpu.get("spdisplays_ndrvs").and_then(|v| v.as_array()) {
                for d in ndrvs {
                    if let Some(n) = d.get("_name").and_then(|v| v.as_str()) {
                        labels.push(n.to_string());
                    }
                }
            }
        }
    }
    labels
}

#[cfg(not(target_os = "macos"))]
fn macos_display_labels() -> Vec<String> {
    Vec::new()
}

#[tauri::command]
pub fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let monitors = app
        .available_monitors()
        .map_err(|e| format!("Failed to list monitors: {e}"))?;
    let primary_name = app
        .primary_monitor()
        .ok()
        .flatten()
        .and_then(|m| m.name().cloned());

    let friendly_labels = macos_display_labels();

    let result = monitors
        .into_iter()
        .enumerate()
        .map(|(idx, m)| {
            let name = m
                .name()
                .cloned()
                .unwrap_or_else(|| format!("DISPLAY{}", idx + 1));
            let label = friendly_labels
                .get(idx)
                .cloned()
                .unwrap_or_else(|| name.clone());
            let size = m.size();
            let pos = m.position();
            let is_primary = primary_name.as_deref() == Some(name.as_str());
            MonitorInfo {
                name,
                label,
                width: size.width,
                height: size.height,
                x: pos.x,
                y: pos.y,
                is_primary,
            }
        })
        .collect();

    Ok(result)
}

const SAME_WINDOW_INIT_SCRIPT: &str = r#"(function(){
  try {
    var origOpen = window.open;
    window.open = function(u) {
      if (u && typeof u === 'string' && u !== 'about:blank') {
        window.location.href = u;
        return window;
      }
      if (u && typeof u === 'object' && u.toString) {
        var s = u.toString();
        if (s && s !== 'about:blank') {
          window.location.href = s;
          return window;
        }
      }
      return origOpen ? origOpen.apply(window, arguments) : window;
    };
  } catch (e) {}
  document.addEventListener('click', function(e) {
    var a = e.target && e.target.closest ? e.target.closest('a[target]') : null;
    if (!a) return;
    var t = (a.getAttribute('target') || '').toLowerCase();
    if (t && t !== '_self' && a.href && /^https?:/i.test(a.href)) {
      e.preventDefault();
      e.stopPropagation();
      window.location.href = a.href;
    }
  }, true);
  document.addEventListener('submit', function(e) {
    var f = e.target;
    if (f && f.getAttribute) {
      var t = (f.getAttribute('target') || '').toLowerCase();
      if (t && t !== '_self') {
        f.setAttribute('target', '_self');
      }
    }
  }, true);
})();"#;

#[tauri::command]
pub fn open_display_window(
    app: AppHandle,
    screen_id: Option<String>,
    monitor_name: Option<String>,
    initial_url: Option<String>,
    layout: Option<String>,
    urls: Option<Vec<String>>,
) -> Result<(), String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let win_label = screen_window_label(&sid);
    let monitors = list_monitors(app.clone())?;
    let target = monitor_name
        .and_then(|name| monitors.iter().find(|m| m.name == name).cloned())
        .or_else(|| monitors.iter().find(|m| !m.is_primary).cloned())
        .or_else(|| monitors.into_iter().next())
        .ok_or_else(|| "No monitors available".to_string())?;

    let layout_mode = layout.as_deref().unwrap_or("single");

    // Close existing display window (and its child webviews) to rebuild clean layout
    if let Some(existing) = app.get_window(&win_label) {
        let _ = existing.close();
    }

    let parent_win = WindowBuilder::new(&app, &win_label)
        .title(format!("dashcycle - {sid}"))
        .position(target.x as f64, target.y as f64)
        .inner_size(target.width as f64, target.height as f64)
        .decorations(false)
        .fullscreen(!cfg!(target_os = "macos"))
        .skip_taskbar(true)
        .build()
        .map_err(|e| format!("Failed to create display window: {e}"))?;

    let scale = parent_win.scale_factor().unwrap_or(1.0);
    let phys = parent_win
        .inner_size()
        .unwrap_or(tauri::PhysicalSize::new(target.width, target.height));
    let win_w = phys.width as f64 / scale;
    let win_h = phys.height as f64 / scale;

    let slots: Vec<(f64, f64, f64, f64)> = match layout_mode {
        "split2" => {
            let half_w = win_w / 2.0;
            vec![(0.0, 0.0, half_w, win_h), (half_w, 0.0, half_w, win_h)]
        }
        "grid4" => {
            let half_w = win_w / 2.0;
            let half_h = win_h / 2.0;
            vec![
                (0.0, 0.0, half_w, half_h),
                (half_w, 0.0, half_w, half_h),
                (0.0, half_h, half_w, half_h),
                (half_w, half_h, half_w, half_h),
            ]
        }
        _ => vec![(0.0, 0.0, win_w, win_h)],
    };

    let url_list = urls.unwrap_or_default();
    let fallback_url = initial_url
        .as_deref()
        .filter(|u| !u.is_empty())
        .unwrap_or("about:blank");

    for (idx, (sx, sy, sw, sh)) in slots.iter().enumerate() {
        let label = screen_slot_label(&sid, idx);
        let slot_url = url_list
            .get(idx)
            .map(|s| s.as_str())
            .filter(|u| !u.is_empty())
            .unwrap_or(fallback_url);

        let parsed_url: tauri::Url = slot_url
            .parse()
            .map_err(|e| format!("Invalid URL '{slot_url}': {e}"))?;

        let builder = WebviewBuilder::new(&label, WebviewUrl::External(parsed_url))
            .initialization_script(SAME_WINDOW_INIT_SCRIPT);
        parent_win
            .add_child(
                builder,
                LogicalPosition::new(*sx, *sy),
                LogicalSize::new(*sw, *sh),
            )
            .map_err(|e| format!("Failed to add child webview '{label}': {e}"))?;
    }

    Ok(())
}

#[tauri::command]
pub fn close_display_window(app: AppHandle, screen_id: Option<String>) -> Result<(), String> {
    let sid = screen_id.unwrap_or_else(|| "screen-1".to_string());
    let win_label = screen_window_label(&sid);
    if let Some(win) = app.get_window(&win_label) {
        win.close()
            .map_err(|e| format!("Failed to close display window: {e}"))?;
    }
    Ok(())
}

pub fn navigate_display(
    app: &AppHandle,
    screen_id: &str,
    url: &str,
    zoom_percent: u16,
    custom_css: &str,
    custom_js: &str,
    login_username: &str,
    login_password: &str,
) {
    let label = screen_slot_label(screen_id, 0);
    if let Some(wv) = app.get_webview(&label) {
        if let Ok(parsed) = url.parse() {
            if wv.navigate(parsed).is_err() {
                if let Ok(u_json) = serde_json::to_string(url) {
                    let _ = wv.eval(&format!("window.location.replace({});", u_json));
                }
            }
        }
        let scale = (zoom_percent.clamp(50, 200) as f64) / 100.0;
        let _ = wv.set_zoom(scale);
        let css = custom_css.trim().to_string();
        let js = custom_js.trim().to_string();
        let user = login_username.trim().to_string();
        let pass = login_password.to_string();
        let url_owned = url.to_string();
        let _ = &url_owned;
        let app_clone = app.clone();
        let wv_clone = wv.clone();
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(700)).await;
            let _ = wv_clone.eval(SAME_WINDOW_INIT_SCRIPT);
            if !css.is_empty() {
                let escaped = css.replace('\\', "\\\\").replace('`', "\\`");
                let script = format!(
                    "var s=document.getElementById('dashcycle-css')||document.createElement('style');s.id='dashcycle-css';s.textContent=`{}`;document.head.appendChild(s);",
                    escaped
                );
                let _ = wv_clone.eval(&script);
            }
            if !user.is_empty() && !pass.is_empty() {
                let u_json = serde_json::to_string(&user).unwrap_or_default();
                let p_json = serde_json::to_string(&pass).unwrap_or_default();
                let login_script = format!(
                    "(function(){{var tries=0;var iv=setInterval(function(){{tries++;var p=document.querySelector('input[type=\"password\"]');if(!p){{if(tries>=10)clearInterval(iv);return;}}clearInterval(iv);var setVal=Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set;var inputs=Array.from(document.querySelectorAll('input:not([type=\"hidden\"]):not([type=\"password\"]):not([type=\"checkbox\"]):not([type=\"submit\"])'));var u=inputs.find(function(i){{return /email|user|login|name|id/i.test((i.name||'')+(i.id||'')+(i.placeholder||''))||i.type==='email'||i.type==='text';}});if(u){{setVal.call(u,{});u.dispatchEvent(new Event('input',{{bubbles:true}}));u.dispatchEvent(new Event('change',{{bubbles:true}}));}}setVal.call(p,{});p.dispatchEvent(new Event('input',{{bubbles:true}}));p.dispatchEvent(new Event('change',{{bubbles:true}}));var btn=document.querySelector('button[type=\"submit\"],input[type=\"submit\"]');if(btn)setTimeout(function(){{btn.click();}},250);}},500);}})();",
                    u_json, p_json
                );
                let _ = wv_clone.eval(&login_script);
            }
            if !js.is_empty() {
                let script = format!("try{{ {} }}catch(e){{ console.error(e); }}", js);
                let _ = wv_clone.eval(&script);
            }
            if let Some(sched) = app_clone.try_state::<crate::scheduler::SharedScheduler>() {
                let (show_qr, port, qr_pos, qr_scale) = {
                    let g = sched.lock().await;
                    (
                        g.config.settings.remote_enabled && g.config.settings.show_qr_on_tv,
                        g.config.settings.remote_port,
                        g.config.settings.qr_position.clone(),
                        g.config.settings.qr_scale,
                    )
                };
                if show_qr {
                    let ip = crate::remote::get_local_ip().unwrap_or_else(|| "127.0.0.1".to_string());
                    let remote_url = format!("http://{ip}:{port}");
                    let svg_html = qrcode::QrCode::new(remote_url.as_bytes())
                        .map(|code| {
                            code.render::<qrcode::render::svg::Color>()
                                .min_dimensions(72, 72)
                                .max_dimensions(72, 72)
                                .dark_color(qrcode::render::svg::Color("#090d0b"))
                                .light_color(qrcode::render::svg::Color("#ffffff"))
                                .build()
                        })
                        .unwrap_or_default();
                    let svg_json = serde_json::to_string(&svg_html).unwrap_or_default();
                    let pos_css = match qr_pos.as_str() {
                        "top-left" => "top:12px;left:12px;transform-origin:top left",
                        "top-right" => "top:12px;right:12px;transform-origin:top right",
                        "bottom-left" => "bottom:12px;left:12px;transform-origin:bottom left",
                        _ => "bottom:12px;right:12px;transform-origin:bottom right",
                    };
                    let scale_val = (qr_scale.clamp(50, 200) as f64) / 100.0;
                    let qr_script = format!(
                        "(function(){{function ensureQr(){{if(!document.body||document.getElementById('dashcycle-qr'))return;var d=document.createElement('div');d.id='dashcycle-qr';d.style.cssText='position:fixed;{pos};transform:scale({sc});z-index:2147483647;background:rgba(9,13,11,0.88);border:1px solid #10b981;border-radius:10px;padding:6px;text-align:center;font-family:system-ui,sans-serif;color:#e6f4ec;box-shadow:0 4px 16px rgba(0,0,0,0.4)';d.innerHTML='<div style=\"border-radius:4px;overflow:hidden;line-height:0\">'+{svg}+'</div><div style=\"font-size:9px;margin-top:3px;color:#10b981\">Remote</div>';document.body.appendChild(d);}}ensureQr();setInterval(ensureQr,2000);}})();",
                        pos = pos_css,
                        sc = scale_val,
                        svg = svg_json
                    );
                    let _ = wv_clone.eval(&qr_script);
                    let wv_qr2 = wv_clone.clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(3000)).await;
                        let _ = wv_qr2.eval(&qr_script);
                    });
                }
            }
        });
    }
}

pub fn apply_qr_to_all_displays(
    app: &AppHandle,
    show_qr: bool,
    port: u16,
    qr_pos: &str,
    qr_scale: u16,
) {
    let script = if !show_qr {
        "var el=document.getElementById('dashcycle-qr');if(el)el.remove();".to_string()
    } else {
        let ip = crate::remote::get_local_ip().unwrap_or_else(|| "127.0.0.1".to_string());
        let remote_url = format!("http://{ip}:{port}");
        let svg_html = qrcode::QrCode::new(remote_url.as_bytes())
            .map(|code| {
                code.render::<qrcode::render::svg::Color>()
                    .min_dimensions(84, 84)
                    .dark_color(qrcode::render::svg::Color("#090d0b"))
                    .light_color(qrcode::render::svg::Color("#ffffff"))
                    .build()
            })
            .unwrap_or_default();
        let svg_json = serde_json::to_string(&svg_html).unwrap_or_else(|_| "\"\"".to_string());
        let pos_css = match qr_pos {
            "top-left" => "top:12px;left:12px;transform-origin:top left",
            "top-right" => "top:12px;right:12px;transform-origin:top right",
            "bottom-left" => "bottom:12px;left:12px;transform-origin:bottom left",
            _ => "bottom:12px;right:12px;transform-origin:bottom right",
        };
        let scale_val = (qr_scale.clamp(50, 200) as f64) / 100.0;
        format!(
            "(function(){{var old=document.getElementById('dashcycle-qr');if(old)old.remove();if(!document.body)return;var d=document.createElement('div');d.id='dashcycle-qr';d.style.cssText='position:fixed;{pos};transform:scale({sc});z-index:2147483647;background:rgba(9,13,11,0.88);border:1px solid #10b981;border-radius:10px;padding:6px;text-align:center;font-family:system-ui,sans-serif;color:#e6f4ec;box-shadow:0 4px 16px rgba(0,0,0,0.4)';d.innerHTML='<div style=\"border-radius:4px;overflow:hidden;line-height:0\">'+{svg}+'</div><div style=\"font-size:9px;margin-top:3px;color:#10b981\">Remote</div>';document.body.appendChild(d);}})();",
            pos = pos_css,
            sc = scale_val,
            svg = svg_json
        )
    };
    for (label, wv) in app.webviews() {
        if label.starts_with("display-") {
            let _ = wv.eval(&script);
        }
    }
}

pub fn reload_display(app: &AppHandle, screen_id: &str) {
    for idx in 0..4 {
        let label = screen_slot_label(screen_id, idx);
        if let Some(wv) = app.get_webview(&label) {
            let _ = wv.eval("window.location.reload()");
        }
    }
}

#[tauri::command]
pub fn open_login_window(app: AppHandle, url: String) -> Result<(), String> {
    let label = "login";
    if let Some(existing) = app.get_webview_window(label) {
        let _ = existing.set_focus();
        if let Ok(parsed) = url.parse() {
            let _ = existing.navigate(parsed);
        }
        return Ok(());
    }

    let parsed_url: tauri::Url = url
        .parse()
        .map_err(|e| format!("Invalid URL '{url}': {e}"))?;

    WebviewWindowBuilder::new(&app, label, WebviewUrl::External(parsed_url))
        .title("dashcycle - Login")
        .inner_size(960.0, 680.0)
        .center()
        .initialization_script(SAME_WINDOW_INIT_SCRIPT)
        .build()
        .map_err(|e| format!("Failed to create login window: {e}"))?;

    Ok(())
}

#[tauri::command]
pub fn identify_monitors(app: AppHandle) -> Result<(), String> {
    let raw_monitors = app
        .available_monitors()
        .map_err(|e| format!("Failed to list monitors: {e}"))?;
    let friendly_labels = macos_display_labels();
    for (idx, m) in raw_monitors.into_iter().enumerate() {
        let label = format!("identify-{idx}");
        if let Some(existing) = app.get_webview_window(&label) {
            let _ = existing.close();
        }
        let scale = m.scale_factor();
        let pos = m.position();
        let size = m.size();
        let lx = (pos.x as f64 / scale) + ((size.width as f64 / scale) / 2.0) - 180.0;
        let ly = (pos.y as f64 / scale) + ((size.height as f64 / scale) / 2.0) - 90.0;
        let display_name = friendly_labels
            .get(idx)
            .cloned()
            .or_else(|| m.name().cloned())
            .unwrap_or_else(|| format!("Display {}", idx + 1));
        let url = format!(
            "index.html?identify={}&name={}&res={}x{}",
            idx + 1,
            display_name.replace('&', " "),
            size.width,
            size.height
        );
        if let Ok(win) = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(url.into()))
            .position(lx, ly)
            .inner_size(360.0, 180.0)
            .decorations(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .build()
        {
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                let _ = win.close();
            });
        }
    }
    Ok(())
}
