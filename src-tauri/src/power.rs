use chrono::{Local, NaiveTime, TimeZone};
use std::process::Command;

/// Executes an immediate OS power action: "shutdown", "restart", or "sleep".
pub fn execute_power_action(action: &str) -> Result<(), String> {
    match action {
        "shutdown" => run_shutdown(),
        "restart" => run_restart(),
        "sleep" => run_sleep(),
        other => Err(format!("Unknown power action: {}", other)),
    }
}

/// Schedules the next OS wake-up at `HH:MM` (24h local time) where supported.
/// Returns a short status message describing what was scheduled.
pub fn schedule_next_wake(time_hhmm: &str) -> Result<String, String> {
    let parsed = NaiveTime::parse_from_str(time_hhmm.trim(), "%H:%M")
        .map_err(|e| format!("Invalid wake time '{}': {}", time_hhmm, e))?;

    let now = Local::now();
    let mut target_naive = now.date_naive().and_time(parsed);
    if target_naive <= now.naive_local() {
        target_naive += chrono::Duration::days(1);
    }
    let target_dt = Local
        .from_local_datetime(&target_naive)
        .single()
        .ok_or_else(|| "Ambiguous local wake time".to_string())?;
    let unix_ts = target_dt.timestamp();

    #[cfg(target_os = "linux")]
    {
        let ts_str = unix_ts.to_string();
        let status = Command::new("rtcwake")
            .args(["-m", "no", "-t", &ts_str])
            .status()
            .or_else(|_| {
                Command::new("sudo")
                    .args(["-n", "rtcwake", "-m", "no", "-t", &ts_str])
                    .status()
            })
            .map_err(|e| format!("Failed to run rtcwake: {}", e))?;

        if status.success() {
            Ok(format!("Linux RTC wake scheduled for {}", target_dt.format("%Y-%m-%d %H:%M")))
        } else {
            Err("rtcwake requires root/sudoers NOPASSWD permission".to_string())
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = unix_ts;
        let time_str = parsed.format("%H:%M:00").to_string();
        let status = Command::new("pmset")
            .args(["repeat", "wakeorpoweron", "MTWRFSU", &time_str])
            .status()
            .or_else(|_| {
                Command::new("sudo")
                    .args(["-n", "pmset", "repeat", "wakeorpoweron", "MTWRFSU", &time_str])
                    .status()
            })
            .map_err(|e| format!("Failed to run pmset: {}", e))?;

        if status.success() {
            Ok(format!("macOS pmset wake scheduled daily at {}", time_str))
        } else {
            Err("pmset repeat requires admin/sudoers NOPASSWD permission".to_string())
        }
    }

    #[cfg(target_os = "windows")]
    {
        let _ = unix_ts;
        let time_str = parsed.format("%H:%M").to_string();
        let ps_script = format!(
            "$action = New-ScheduledTaskAction -Execute 'cmd.exe' -Argument '/c exit 0'; \
             $trigger = New-ScheduledTaskTrigger -Daily -At '{time}'; \
             $settings = New-ScheduledTaskSettingsSet -WakeToRun -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries; \
             Register-ScheduledTask -TaskName 'DashcycleAutoWake' -Action $action -Trigger $trigger -Settings $settings -Force | Out-Null",
            time = time_str
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
            .status()
            .map_err(|e| format!("Failed to register wake task: {}", e))?;

        if status.success() {
            Ok(format!("Windows Wake Timer scheduled daily at {} (works from Sleep/Hibernate)", time_str))
        } else {
            Err("Failed to register Windows Wake Timer task".to_string())
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = unix_ts;
        Err("Auto-wake is not supported on this OS".to_string())
    }
}

fn run_shutdown() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("shutdown")
            .args(["/s", "/t", "0"])
            .spawn()
            .map_err(|e| format!("Shutdown failed: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args(["-e", "tell app \"System Events\" to shut down"])
            .spawn()
            .map_err(|e| format!("Shutdown failed: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("systemctl")
            .arg("poweroff")
            .spawn()
            .or_else(|_| Command::new("shutdown").args(["-h", "now"]).spawn())
            .map_err(|e| format!("Shutdown failed: {}", e))?;
        Ok(())
    }
}

fn run_restart() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("shutdown")
            .args(["/r", "/t", "0"])
            .spawn()
            .map_err(|e| format!("Restart failed: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args(["-e", "tell app \"System Events\" to restart"])
            .spawn()
            .map_err(|e| format!("Restart failed: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("systemctl")
            .arg("reboot")
            .spawn()
            .or_else(|_| Command::new("shutdown").args(["-r", "now"]).spawn())
            .map_err(|e| format!("Restart failed: {}", e))?;
        Ok(())
    }
}

fn run_sleep() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("rundll32.exe")
            .args(["powrprof.dll,SetSuspendState", "0,1,0"])
            .spawn()
            .map_err(|e| format!("Sleep failed: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("pmset")
            .arg("sleepnow")
            .spawn()
            .map_err(|e| format!("Sleep failed: {}", e))?;
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("systemctl")
            .arg("suspend")
            .spawn()
            .map_err(|e| format!("Sleep failed: {}", e))?;
        Ok(())
    }
}
