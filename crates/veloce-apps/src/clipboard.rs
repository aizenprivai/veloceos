use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use veloce_core::error::{Result, VeloceError};

/// Veloce Clipboard — Persistent pinned clipboard snippets (complements KDE Klipper).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClipboardPin {
    pub id: String,
    pub label: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClipboardStore {
    pub pins: Vec<ClipboardPin>,
}

impl ClipboardStore {
    pub fn default_path() -> PathBuf {
        veloce_core::config::VeloceConfig::data_dir().join("clipboard-pins.json")
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path).map_err(|source| VeloceError::Io {
            path: path.display().to_string(),
            source,
        })?;
        serde_json::from_str(&raw).map_err(|e| VeloceError::Serialization(e.to_string()))
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| VeloceError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        let raw = serde_json::to_string_pretty(self)
            .map_err(|e| VeloceError::Serialization(e.to_string()))?;
        fs::write(path, raw).map_err(|source| VeloceError::Io {
            path: path.display().to_string(),
            source,
        })
    }

    pub fn add_pin(&mut self, label: impl Into<String>, content: impl Into<String>) -> ClipboardPin {
        let pin = ClipboardPin {
            id: format!("pin-{}", self.pins.len() + 1),
            label: label.into(),
            content: content.into(),
            created_at: Utc::now(),
        };
        self.pins.push(pin.clone());
        pin
    }
}
