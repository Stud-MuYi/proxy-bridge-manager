use super::ProxyConfig;
use std::fs;
use std::path::PathBuf;

const MARKER_START: &str = "# >>> flclash-proxy-manager >>>";
const MARKER_END: &str = "# <<< flclash-proxy-manager <<<";

fn shell_files() -> Vec<PathBuf> {
    let home = dirs_home();
    vec![home.join(".bashrc"), home.join(".profile")]
}

fn dirs_home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".to_string()))
}

fn build_block(config: &ProxyConfig) -> String {
    let url = config.url();
    let http_url = config.http_url();
    format!(
        "{start}\n\
         export http_proxy=\"{http}\"\n\
         export https_proxy=\"{http}\"\n\
         export all_proxy=\"{all}\"\n\
         export no_proxy=\"localhost,127.0.0.1,::1\"\n\
         {end}\n",
        start = MARKER_START,
        http = http_url,
        all = url,
        end = MARKER_END,
    )
}

fn remove_block(content: &str) -> String {
    let mut result = String::new();
    let mut in_block = false;
    for line in content.lines() {
        if line.trim() == MARKER_START {
            in_block = true;
            continue;
        }
        if line.trim() == MARKER_END {
            in_block = false;
            continue;
        }
        if !in_block {
            result.push_str(line);
            result.push('\n');
        }
    }
    result
}

pub fn is_enabled() -> bool {
    let home = dirs_home();
    if let Ok(content) = fs::read_to_string(home.join(".bashrc")) {
        if content.contains(MARKER_START) {
            return true;
        }
    }
    false
}

pub fn enable(config: &ProxyConfig) -> Result<(), String> {
    let block = build_block(config);
    for path in shell_files() {
        let content = fs::read_to_string(&path).unwrap_or_default();
        let cleaned = remove_block(&content);
        let new_content = format!("{}{}", cleaned.trim_end_matches('\n'), "\n\n");
        let new_content = format!("{}{}", new_content, block);
        fs::write(&path, new_content)
            .map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;
    }
    Ok(())
}

pub fn disable() -> Result<(), String> {
    for path in shell_files() {
        if !path.exists() {
            continue;
        }
        let content = fs::read_to_string(&path).unwrap_or_default();
        if content.contains(MARKER_START) {
            let cleaned = remove_block(&content);
            fs::write(&path, cleaned)
                .map_err(|e| format!("Failed to write {}: {}", path.display(), e))?;
        }
    }
    Ok(())
}
