use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use toml;

use crate::types::{AppConfig, AudioConfig, HotkeyConfig, LlmConfig, UiConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigFile {
    pub llm: LlmConfig,
    pub audio: AudioConfig,
    pub hotkey: HotkeyConfig,
    pub ui: UiConfig,
}

impl ConfigFile {
    pub fn path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| {
            log::warn!("no config dir found; using fallback");
            std::path::PathBuf::from(".")
        });
        base.join("chat-buddy").join("config.toml")
    }

    pub fn load() -> Result<Self, ConfigError> {
        let path = Self::path();
        if !path.exists() {
            let default = ConfigFile::default();
            default.save()?;
            return Ok(default);
        }
        let content = std::fs::read_to_string(&path).map_err(|e| ConfigError::Io(path.clone(), e))?;
        toml::from_str(&content).map_err(|e| ConfigError::Parse(path.clone(), e))
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ConfigError::Io(parent.to_path_buf(), e))?;
        }
        let content = toml::to_string_pretty(self).map_err(|e| ConfigError::Serialize(path.clone(), e))?;
        std::fs::write(&path, content).map_err(|e| ConfigError::Io(path, e))
    }

    pub fn to_app_config(&self) -> AppConfig {
        AppConfig {
            llm: self.llm.clone(),
            audio: self.audio.clone(),
            hotkey: self.hotkey.clone(),
            ui: self.ui.clone(),
        }
    }
}

impl Default for ConfigFile {
    fn default() -> Self {
        AppConfig::default().into()
    }
}

impl From<AppConfig> for ConfigFile {
    fn from(cfg: AppConfig) -> Self {
        Self {
            llm: cfg.llm,
            audio: cfg.audio,
            hotkey: cfg.hotkey,
            ui: cfg.ui,
        }
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Io(PathBuf, std::io::Error),
    Parse(PathBuf, toml::de::Error),
    Serialize(PathBuf, toml::ser::Error),
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(path, e) => write!(f, "config io error at {}: {e}", path.display()),
            ConfigError::Parse(path, e) => write!(f, "config parse error at {}: {e}", path.display()),
            ConfigError::Serialize(path, e) => write!(f, "config serialize error at {}: {e}", path.display()),
        }
    }
}

impl std::error::Error for ConfigError {}
