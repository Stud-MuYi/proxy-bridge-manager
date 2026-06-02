use super::ProxyConfig;
use std::fs;
use std::process::Command;

const HELPER_PATH: &str = "/usr/lib/proxy-bridge-manager/proxy-helper.sh";

fn state_file_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/root".to_string());
    format!("{}/.proxy-bridge-manager/snap-state", home)
}

pub fn is_enabled() -> bool {
    // Check user-writable state file instead of snap get (requires root)
    let path = state_file_path();
    fs::read_to_string(&path)
        .map(|s| s.trim() == "on")
        .unwrap_or(false)
}

pub fn enable(config: &ProxyConfig) -> Result<(), String> {
    call_helper(config, "snap:on")?;
    // Write state file on success
    let path = state_file_path();
    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Err(e) = fs::write(&path, "on") {
        eprintln!("Warning: failed to write snap state file: {}", e);
    }
    Ok(())
}

pub fn disable(config: &ProxyConfig) -> Result<(), String> {
    call_helper(config, "snap:off")?;
    // Remove state file on success
    let path = state_file_path();
    if let Err(e) = fs::remove_file(&path) {
        if e.kind() != std::io::ErrorKind::NotFound {
            eprintln!("Warning: failed to remove snap state file: {}", e);
        }
    }
    Ok(())
}

/// Update the snap state file without calling pkexec.
/// Used by batch operations that already called pkexec.
pub fn mark_state(enabled: bool) {
    let path = state_file_path();
    if enabled {
        if let Some(dir) = std::path::Path::new(&path).parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Err(e) = fs::write(&path, "on") {
            eprintln!("Warning: failed to write snap state file: {}", e);
        }
    } else {
        if let Err(e) = fs::remove_file(&path) {
            if e.kind() != std::io::ErrorKind::NotFound {
                eprintln!("Warning: failed to remove snap state file: {}", e);
            }
        }
    }
}

fn call_helper(config: &ProxyConfig, action: &str) -> Result<(), String> {
    let status = Command::new("pkexec")
        .args([
            HELPER_PATH,
            &config.host,
            &config.port.to_string(),
            config.proxy_type.scheme(),
            action,
        ])
        .status()
        .map_err(|e| format!("Failed to run pkexec: {}", e))?;
    if status.success() {
        Ok(())
    } else {
        Err("pkexec for snap proxy failed".to_string())
    }
}
