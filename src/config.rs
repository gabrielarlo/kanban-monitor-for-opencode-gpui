use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_SERVER_URL: &str = "http://localhost:8080";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_server_url")]
    pub server_url: String,
    #[serde(default = "default_theme")]
    pub theme: String,
}

fn default_server_url() -> String {
    DEFAULT_SERVER_URL.to_string()
}

fn default_theme() -> String {
    "light".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server_url: default_server_url(),
            theme: default_theme(),
        }
    }
}

/// Per-platform config location: macOS uses Application Support, everything
/// else follows XDG.
pub fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    if cfg!(target_os = "macos") {
        PathBuf::from(home).join("Library/Application Support/kanban-monitor-gpui/config.json")
    } else {
        let base = std::env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
        PathBuf::from(base).join("kanban-monitor-gpui/config.json")
    }
}

pub fn load() -> Config {
    load_from(&config_path())
}

pub fn save(config: &Config) -> io::Result<()> {
    save_to(&config_path(), config)
}

pub fn load_from(path: &Path) -> Config {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save_to(path: &Path, config: &Config) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(config)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trips_and_falls_back_on_garbage() {
        let dir = std::env::temp_dir().join(format!("kanban-gpui-config-{}", std::process::id()));
        let path = dir.join("config.json");
        let config = Config {
            server_url: "http://example.test:9000".into(),
            theme: "dark".into(),
        };
        save_to(&path, &config).unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded.server_url, config.server_url);
        assert_eq!(loaded.theme, config.theme);
        // A config written before `theme` existed still loads.
        fs::write(&path, r#"{"server_url":"http://legacy.test"}"#).unwrap();
        let legacy = load_from(&path);
        assert_eq!(legacy.server_url, "http://legacy.test");
        assert_eq!(legacy.theme, "light");
        fs::write(&path, "not json").unwrap();
        assert_eq!(load_from(&path).server_url, DEFAULT_SERVER_URL);
        fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn config_round_trips_named_theme() {
        let dir =
            std::env::temp_dir().join(format!("kanban-gpui-config-named-{}", std::process::id()));
        let path = dir.join("config.json");
        let config = Config {
            server_url: "http://example.test:9000".into(),
            theme: "Ayu Dark".into(),
        };
        save_to(&path, &config).unwrap();
        let loaded = load_from(&path);
        assert_eq!(loaded.theme, "Ayu Dark");
        // Legacy "dark" string loads as-is so resolver can map it.
        fs::write(&path, r#"{"server_url":"http://x","theme":"dark"}"#).unwrap();
        let legacy_dark = load_from(&path);
        assert_eq!(legacy_dark.theme, "dark");
        fs::remove_dir_all(dir).ok();
    }
}
