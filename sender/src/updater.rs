use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Deserialize;

const RELEASES_LATEST_URL: &str = "https://api.github.com/repos/ADTCyan/Screenlan/releases/latest";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Downloading(String),
    ReadyToRestart(String),
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

/// Remove any `.old` executable left behind by a previous Windows in-place update.
pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = old_backup_path(&exe);
        if old.exists() {
            let _ = std::fs::remove_file(&old);
        }
        let tmp = temp_download_path(&exe);
        if tmp.exists() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}

/// Spawns a daemon thread that checks GitHub Releases on startup and every 6 hours,
/// silently downloading and replacing the executable in place when a newer release exists.
pub fn start_background_updater(status: Arc<Mutex<UpdateStatus>>) {
    std::thread::spawn(move || {
        // Let the UI finish launching cleanly first
        std::thread::sleep(Duration::from_secs(3));

        loop {
            if let Ok(Some(new_version)) = check_and_apply_update(&status) {
                if let Ok(mut s) = status.lock() {
                    *s = UpdateStatus::ReadyToRestart(new_version);
                }
                // Stop polling once the update is staged and ready
                break;
            }
            std::thread::sleep(Duration::from_secs(6 * 60 * 60));
        }
    });
}

/// Triggers an immediate manual update check in a background thread.
pub fn check_now_async(status: Arc<Mutex<UpdateStatus>>) {
    std::thread::spawn(move || {
        if let Ok(mut s) = status.lock() {
            if matches!(*s, UpdateStatus::Checking | UpdateStatus::Downloading(_) | UpdateStatus::ReadyToRestart(_)) {
                return;
            }
            *s = UpdateStatus::Checking;
        }
        match check_and_apply_update(&status) {
            Ok(Some(new_version)) => {
                if let Ok(mut s) = status.lock() {
                    *s = UpdateStatus::ReadyToRestart(new_version);
                }
            }
            Ok(None) => {
                if let Ok(mut s) = status.lock() {
                    *s = UpdateStatus::UpToDate;
                }
            }
            Err(_) => {
                if let Ok(mut s) = status.lock() {
                    *s = UpdateStatus::Idle;
                }
            }
        }
    });
}

/// Relaunch the newly updated executable and exit the current process.
pub fn restart_into_new_version() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("Cannot locate executable: {e}"))?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::Command::new(&exe)
        .args(&args)
        .spawn()
        .map_err(|e| format!("Failed to relaunch ScreenLAN: {e}"))?;
    std::process::exit(0);
}

fn expected_asset_name() -> Option<&'static str> {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    {
        Some("screenlan-sender-windows-x64.exe")
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        Some("screenlan-sender-linux-amd64")
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        Some("screenlan-sender-macos-aarch64")
    }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    {
        Some("screenlan-sender-macos-x64")
    }
    #[cfg(not(any(
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
    )))]
    {
        None
    }
}

fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let cleaned = tag.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer_version(remote_tag: &str, current: &str) -> bool {
    match (parse_semver(remote_tag), parse_semver(current)) {
        (Some(r), Some(c)) => r > c,
        _ => false,
    }
}

fn old_backup_path(exe: &Path) -> PathBuf {
    let mut name = exe
        .file_name()
        .unwrap_or_default()
        .to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

fn temp_download_path(exe: &Path) -> PathBuf {
    let mut name = exe
        .file_name()
        .unwrap_or_default()
        .to_os_string();
    name.push(".update.tmp");
    exe.with_file_name(name)
}

fn check_and_apply_update(status: &Arc<Mutex<UpdateStatus>>) -> Result<Option<String>, String> {
    let asset_name = match expected_asset_name() {
        Some(n) => n,
        None => return Ok(None),
    };

    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(120))
        .user_agent(format!("ScreenLAN/{CURRENT_VERSION}"))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let release: GitHubRelease = client
        .get(RELEASES_LATEST_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| format!("Update check failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("GitHub API status error: {e}"))?
        .json()
        .map_err(|e| format!("Invalid GitHub API response: {e}"))?;

    if !is_newer_version(&release.tag_name, CURRENT_VERSION) {
        return Ok(None);
    }

    let asset = match release.assets.iter().find(|a| a.name == asset_name) {
        Some(a) => a,
        None => return Ok(None),
    };

    let exe_path = std::env::current_exe().map_err(|e| e.to_string())?;
    let tmp_path = temp_download_path(&exe_path);

    // Check write permission before downloading
    let mut out_file = File::create(&tmp_path).map_err(|e| format!("Cannot stage update: {e}"))?;

    if let Ok(mut s) = status.lock() {
        *s = UpdateStatus::Downloading(release.tag_name.clone());
    }

    let mut resp = client
        .get(&asset.browser_download_url)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            format!("Update download failed: {e}")
        })?;

    let written = io::copy(&mut resp, &mut out_file).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        format!("Failed to write update binary: {e}")
    })?;
    drop(out_file);

    // Basic sanity check: binary must be at least 512 KB
    if written < 512 * 1024 {
        let _ = std::fs::remove_file(&tmp_path);
        return Err("Downloaded update file is unexpectedly small".to_string());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o755));
    }

    // In-place atomic replacement without running an installer
    #[cfg(target_os = "windows")]
    {
        let backup_path = old_backup_path(&exe_path);
        if backup_path.exists() {
            let _ = std::fs::remove_file(&backup_path);
        }
        // Windows allows renaming a running executable even though it cannot be overwritten directly
        std::fs::rename(&exe_path, &backup_path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            format!("Failed to move running exe aside: {e}")
        })?;
        if let Err(e) = std::fs::rename(&tmp_path, &exe_path) {
            // Roll back on failure
            let _ = std::fs::rename(&backup_path, &exe_path);
            let _ = std::fs::remove_file(&tmp_path);
            return Err(format!("Failed to place updated exe: {e}"));
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        std::fs::rename(&tmp_path, &exe_path).map_err(|e| {
            let _ = std::fs::remove_file(&tmp_path);
            format!("Failed to replace executable: {e}")
        })?;
    }

    Ok(Some(release.tag_name))
}
