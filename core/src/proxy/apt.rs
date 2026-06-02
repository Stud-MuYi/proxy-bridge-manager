use super::ProxyConfig;
use std::path::Path;
use std::process::Command;

const APT_PROXY_PATH: &str = "/etc/apt/apt.conf.d/99proxy";
const HELPER_PATH: &str = "/usr/lib/proxy-bridge-manager/proxy-helper.sh";

pub fn is_enabled() -> bool {
    Path::new(APT_PROXY_PATH).exists()
}

pub fn enable(config: &ProxyConfig) -> Result<(), String> {
    call_helper(config, "apt:on")
}

pub fn disable(config: &ProxyConfig) -> Result<(), String> {
    call_helper(config, "apt:off")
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
        Err("pkexec for apt proxy failed".to_string())
    }
}
