use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub port: u16,
    pub monitor: usize,
    pub fps: u32,
    pub quality: u8,
    pub scale: f32,
    pub auto_start_broadcast: bool,
    pub minimize_to_tray: bool,
    pub adaptive_quality: bool,
    pub allow_remote_input: bool,
    pub audio_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            port: 9876,
            monitor: 0,
            fps: 30,
            quality: 75,
            scale: 1.0,
            auto_start_broadcast: false,
            minimize_to_tray: true,
            adaptive_quality: true,
            allow_remote_input: false,
            audio_enabled: false,
        }
    }
}

fn config_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("ScreenLAN"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|p| {
            PathBuf::from(p)
                .join("Library")
                .join("Application Support")
                .join("ScreenLAN")
        })
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
            .map(|p| p.join("screenlan"))
    }
}

impl AppSettings {
    pub fn load() -> Self {
        if let Some(dir) = config_dir() {
            let path = dir.join("settings.json");
            if let Ok(raw) = std::fs::read_to_string(path) {
                if let Ok(parsed) = serde_json::from_str::<Self>(&raw) {
                    return parsed;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(dir) = config_dir() {
            let _ = std::fs::create_dir_all(&dir);
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(dir.join("settings.json"), json);
            }
        }
    }
}

/// Checks whether ScreenLAN is registered to launch automatically at OS login.
pub fn is_login_autostart_enabled() -> bool {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "ScreenLAN",
            ])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    #[cfg(target_os = "linux")]
    {
        std::env::var_os("HOME")
            .map(|h| {
                PathBuf::from(h)
                    .join(".config/autostart/screenlan.desktop")
                    .exists()
            })
            .unwrap_or(false)
    }

    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(|h| {
                PathBuf::from(h)
                    .join("Library/LaunchAgents/fr.adt-app.screenlan.plist")
                    .exists()
            })
            .unwrap_or(false)
    }
}

/// Enables or disables automatic launch of ScreenLAN at OS login.
pub fn set_login_autostart(enabled: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Cannot locate exe: {e}"))?;
    let exe_str = exe.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    {
        if enabled {
            let value = format!("\"{exe_str}\" --auto-start");
            let out = std::process::Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "ScreenLAN",
                    "/t",
                    "REG_SZ",
                    "/d",
                    &value,
                    "/f",
                ])
                .output()
                .map_err(|e| format!("reg add error: {e}"))?;
            if !out.status.success() {
                return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
            }
        } else {
            let _ = std::process::Command::new("reg")
                .args([
                    "delete",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                    "/v",
                    "ScreenLAN",
                    "/f",
                ])
                .output();
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        let home = std::env::var_os("HOME").ok_or("HOME not set")?;
        let dir = PathBuf::from(home).join(".config/autostart");
        let file = dir.join("screenlan.desktop");
        if enabled {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let content = format!(
                "[Desktop Entry]\nType=Application\nName=ScreenLAN\nExec=\"{exe_str}\" --auto-start\nX-GNOME-Autostart-enabled=true\n"
            );
            std::fs::write(file, content).map_err(|e| e.to_string())?;
        } else {
            let _ = std::fs::remove_file(file);
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or("HOME not set")?;
        let dir = PathBuf::from(home).join("Library/LaunchAgents");
        let file = dir.join("fr.adt-app.screenlan.plist");
        if enabled {
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let plist = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>fr.adt-app.screenlan</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe_str}</string>
    <string>--auto-start</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#
            );
            std::fs::write(file, plist).map_err(|e| e.to_string())?;
        } else {
            let _ = std::fs::remove_file(file);
        }
        Ok(())
    }
}
