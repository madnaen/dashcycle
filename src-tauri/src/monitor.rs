use serde::Serialize;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

pub const DISPLAY_WINDOW_LABEL: &str = "display";
pub const DISPLAY_LABELS: [&str; 4] = ["display", "display-1", "display-2", "display-3"];

#[derive(Debug, Clone, Serialize)]
pub struct MonitorInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub is_primary: bool,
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

    let result = monitors
        .into_iter()
        .enumerate()
        .map(|(idx, m)| {
            let name = m
                .name()
                .cloned()
                .unwrap_or_else(|| format!("DISPLAY{}", idx + 1));
            let size = m.size();
            let pos = m.position();
            let is_primary = primary_name.as_deref() == Some(name.as_str());
            MonitorInfo {
                name,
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

#[tauri::command]
pub fn open_display_window(
    app: AppHandle,
    monitor_name: Option<String>,
    initial_url: Option<String>,
    layout: Option<String>,
    urls: Option<Vec<String>>,
) -> Result<(), String> {
    let monitors = list_monitors(app.clone())?;
    let target = monitor_name
        .and_then(|name| monitors.iter().find(|m| m.name == name).cloned())
        .or_else(|| monitors.iter().find(|m| !m.is_primary).cloned())
        .or_else(|| monitors.into_iter().next())
        .ok_or_else(|| "No monitors available".to_string())?;

    let layout_mode = layout.as_deref().unwrap_or("single");
    let slots: Vec<(i32, i32, u32, u32)> = match layout_mode {
        "split2" => {
            let half_w = target.width / 2;
            vec![
                (target.x, target.y, half_w, target.height),
                (target.x + half_w as i32, target.y, half_w, target.height),
            ]
        }
        "grid4" => {
            let half_w = target.width / 2;
            let half_h = target.height / 2;
            vec![
                (target.x, target.y, half_w, half_h),
                (target.x + half_w as i32, target.y, half_w, half_h),
                (target.x, target.y + half_h as i32, half_w, half_h),
                (target.x + half_w as i32, target.y + half_h as i32, half_w, half_h),
            ]
        }
        _ => vec![(target.x, target.y, target.width, target.height)],
    };

    // Close any extra windows not in the current layout
    for label in DISPLAY_LABELS.iter().skip(slots.len()) {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.close();
        }
    }

    let url_list = urls.unwrap_or_default();
    let fallback_url = initial_url
        .as_deref()
        .filter(|u| !u.is_empty())
        .unwrap_or("about:blank");

    for (idx, (sx, sy, sw, sh)) in slots.iter().enumerate() {
        let label = DISPLAY_LABELS[idx];
        let slot_url = url_list
            .get(idx)
            .map(|s| s.as_str())
            .filter(|u| !u.is_empty())
            .unwrap_or(fallback_url);

        if let Some(existing) = app.get_webview_window(label) {
            let _ = existing.set_fullscreen(layout_mode == "single");
            let _ = existing.set_position(PhysicalPosition::new(*sx, *sy));
            let _ = existing.set_size(PhysicalSize::new(*sw, *sh));
            let _ = existing.show();
            if let Ok(parsed) = slot_url.parse() {
                let _ = existing.navigate(parsed);
            }
        } else {
            let parsed_url: tauri::Url = slot_url
                .parse()
                .map_err(|e| format!("Invalid URL '{slot_url}': {e}"))?;

            WebviewWindowBuilder::new(&app, label, WebviewUrl::External(parsed_url))
                .title("dashcycle Display")
                .position(*sx as f64, *sy as f64)
                .inner_size(*sw as f64, *sh as f64)
                .decorations(false)
                .fullscreen(layout_mode == "single")
                .skip_taskbar(true)
                .always_on_top(false)
                .build()
                .map_err(|e| format!("Failed to create display window: {e}"))?;
        }
    }

    Ok(())
}

#[tauri::command]
pub fn close_display_window(app: AppHandle) -> Result<(), String> {
    for label in DISPLAY_LABELS {
        if let Some(win) = app.get_webview_window(label) {
            win.close()
                .map_err(|e| format!("Failed to close display window: {e}"))?;
        }
    }
    Ok(())
}

pub fn navigate_display(app: &AppHandle, url: &str) {
    if let Some(win) = app.get_webview_window(DISPLAY_WINDOW_LABEL) {
        if let Ok(parsed) = url.parse() {
            let _ = win.navigate(parsed);
        }
    }
}

pub fn reload_display(app: &AppHandle) {
    for label in DISPLAY_LABELS {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.eval("window.location.reload()");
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
        .build()
        .map_err(|e| format!("Failed to create login window: {e}"))?;

    Ok(())
}

#[tauri::command]
pub fn identify_monitors(app: AppHandle) -> Result<(), String> {
    let monitors = list_monitors(app.clone())?;
    for (idx, m) in monitors.into_iter().enumerate() {
        let label = format!("identify-{idx}");
        if let Some(existing) = app.get_webview_window(&label) {
            let _ = existing.close();
        }
        let html = format!(
            "<html><body style='margin:0;display:flex;align-items:center;justify-content:center;height:100vh;background:#090d0b;color:#10b981;font-family:sans-serif;border:4px solid #10b981;box-sizing:border-box;'><div style='text-align:center'><div style='font-size:48px;font-weight:800'>{}</div><div style='font-size:20px;color:#a1a1aa'>{}x{}</div></div></body></html>",
            m.name, m.width, m.height
        );
        let url_str = format!("data:text/html,{}", html.replace('#', "%23"));
        if let Ok(parsed) = url_str.parse() {
            if let Ok(win) = WebviewWindowBuilder::new(&app, &label, WebviewUrl::External(parsed))
                .position((m.x + (m.width as i32 / 2) - 200) as f64, (m.y + (m.height as i32 / 2) - 100) as f64)
                .inner_size(400.0, 200.0)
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
    }
    Ok(())
}
