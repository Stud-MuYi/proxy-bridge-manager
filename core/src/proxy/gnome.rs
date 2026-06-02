use super::ProxyConfig;
use std::process::Command;

pub fn is_enabled() -> bool {
    let output = Command::new("gsettings")
        .args(["get", "org.gnome.system.proxy", "mode"])
        .output();
    match output {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            s.trim() == "'manual'"
        }
        Err(_) => false,
    }
}

pub fn enable(config: &ProxyConfig) -> Result<(), String> {
    let host = &config.host;
    let port = config.port.to_string();
    let http_port = port.clone();
    let socks_port = port.clone();

    // HTTP proxy
    run_gsettings("set", "org.gnome.system.proxy.http", "host", host)?;
    run_gsettings("set", "org.gnome.system.proxy.http", "port", &http_port)?;

    // HTTPS proxy (uses same host/port)
    run_gsettings("set", "org.gnome.system.proxy.https", "host", host)?;
    run_gsettings("set", "org.gnome.system.proxy.https", "port", &port)?;

    // SOCKS proxy
    run_gsettings("set", "org.gnome.system.proxy.socks", "host", host)?;
    run_gsettings("set", "org.gnome.system.proxy.socks", "port", &socks_port)?;

    // Set mode to manual
    run_gsettings("set", "org.gnome.system.proxy", "mode", "manual")?;

    Ok(())
}

pub fn disable() -> Result<(), String> {
    run_gsettings("set", "org.gnome.system.proxy", "mode", "none")?;
    Ok(())
}

fn run_gsettings(cmd: &str, schema: &str, key: &str, value: &str) -> Result<(), String> {
    let status = Command::new("gsettings")
        .args([cmd, schema, key, value])
        .status()
        .map_err(|e| format!("Failed to run gsettings: {}", e))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("gsettings {} {} {} {} failed", cmd, schema, key, value))
    }
}
