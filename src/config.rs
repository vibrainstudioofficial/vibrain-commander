use crate::fs::listing::SortKey;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SftpSiteProfile {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub use_key: bool,
    pub key_path: String,
    pub initial_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub left_dir: Option<String>,
    pub right_dir: Option<String>,
    pub editor: String,
    pub show_hidden: bool,
    pub human_readable_sizes: bool,
    pub confirm_quit: bool,
    #[serde(alias = "dark_mode")]
    pub classic_mode: bool,
    pub auto_check_updates: bool,
    pub left_sort: SortKey,
    pub left_asc: bool,
    pub right_sort: SortKey,
    pub right_asc: bool,
    pub sftp_sites: Vec<SftpSiteProfile>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            left_dir: None,
            right_dir: None,
            editor: if cfg!(windows) {
                "notepad.exe".to_string()
            } else {
                "vi".to_string()
            },
            show_hidden: false,
            human_readable_sizes: true,
            confirm_quit: true,
            classic_mode: false,
            auto_check_updates: true,
            left_sort: SortKey::Name,
            left_asc: true,
            right_sort: SortKey::Name,
            right_asc: true,
            sftp_sites: Vec::new(),
        }
    }
}

impl AppConfig {
    /// Returns the configuration file path.
    /// In Portable mode (when `portable.flag` exists next to the executable),
    /// configuration is stored right next to the executable instead of `%APPDATA%`.
    pub fn config_path() -> Option<PathBuf> {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(exe_dir) = exe_path.parent() {
                if exe_dir.join("portable.flag").exists() {
                    return Some(exe_dir.join("config.toml"));
                }
            }
        }
        ProjectDirs::from("com", "commander", "commander")
            .map(|dirs| dirs.config_dir().join("config.toml"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(content) => toml::from_str(&content).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(serialized) = toml::to_string_pretty(self) {
            let _ = fs::write(&path, serialized);
        }
    }
}
