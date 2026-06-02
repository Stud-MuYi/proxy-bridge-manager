use super::ProxyConfig;
use std::process::Command;

pub fn is_enabled() -> bool {
    let output = Command::new("git")
        .args(["config", "--global", "http.proxy"])
        .output();
    match output {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            !s.trim().is_empty()
        }
        Err(_) => false,
    }
}

pub fn enable(config: &ProxyConfig) -> Result<(), String> {
    let url = config.http_url();
    run_git_config("http.proxy", &url)?;
    run_git_config("https.proxy", &url)?;
    Ok(())
}

pub fn disable() -> Result<(), String> {
    let _ = run_git_unconfig("http.proxy");
    let _ = run_git_unconfig("https.proxy");
    Ok(())
}

fn run_git_config(key: &str, value: &str) -> Result<(), String> {
    let status = Command::new("git")
        .args(["config", "--global", key, value])
        .status()
        .map_err(|e| format!("Failed to run git config: {}", e))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("git config --global {} failed", key))
    }
}

fn run_git_unconfig(key: &str) -> Result<(), String> {
    let status = Command::new("git")
        .args(["config", "--global", "--unset", key])
        .status()
        .map_err(|e| format!("Failed to run git config --unset: {}", e))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("git config --global --unset {} failed", key))
    }
}
