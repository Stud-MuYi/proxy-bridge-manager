pub mod apt;
pub mod bashrc;
pub mod git;
pub mod gnome;
pub mod snap;

use std::process::Command;

const HELPER_PATH: &str = "/usr/lib/proxy-bridge-manager/proxy-helper.sh";

#[derive(Clone, Debug, PartialEq)]
pub enum ProxyType {
    Http,
    Socks5,
}

impl ProxyType {
    pub fn scheme(&self) -> &'static str {
        match self {
            ProxyType::Http => "http",
            ProxyType::Socks5 => "socks5",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ProxyConfig {
    pub host: String,
    pub port: u16,
    pub proxy_type: ProxyType,
}

impl ProxyConfig {
    pub fn url(&self) -> String {
        format!("{}://{}:{}", self.proxy_type.scheme(), self.host, self.port)
    }

    pub fn http_url(&self) -> String {
        format!("http://{}:{}", self.host, self.port)
    }
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            host: "10.211.55.2".to_string(),
            port: 7890,
            proxy_type: ProxyType::Http,
        }
    }
}

/// Call pkexec once with all privileged (apt/snap) operations batched together.
/// `actions` is a list of "component:on|off" strings, e.g. ["apt:on", "snap:on"].
pub fn batch_privileged(config: &ProxyConfig, actions: &[&str]) -> Result<(), String> {
    if actions.is_empty() {
        return Ok(());
    }
    let port_str = config.port.to_string();
    let mut args: Vec<&str> = vec![
        HELPER_PATH,
        &config.host,
        &port_str,
        config.proxy_type.scheme(),
    ];
    args.extend_from_slice(actions);

    let output = Command::new("pkexec")
        .args(&args)
        .output()
        .map_err(|e| format!("Failed to run pkexec: {}", e))?;
    if output.status.success() {
        Ok(())
    } else {
        let code = output.status.code().unwrap_or(-1);
        let stderr = String::from_utf8_lossy(&output.stderr);
        if code == 126 || code == 127 {
            Err(format!("pkexec: helper script not found or not executable (exit {})", code))
        } else if stderr.contains("dismissed") || stderr.contains("cancelled") {
            Err("Authorization cancelled".to_string())
        } else {
            Err(format!("pkexec failed (exit {}): {}", code, stderr.trim()))
        }
    }
}
