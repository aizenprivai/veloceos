use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use veloce_core::error::{Result, VeloceError};

/// Veloce Focus — Productivity & distraction-management session tracker.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FocusSession {
    pub label: String,
    pub started_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub duration_minutes: u32,
    pub active: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FocusState {
    pub current: Option<FocusSession>,
    pub completed_sessions: u32,
}

impl FocusState {
    pub fn default_path() -> PathBuf {
        veloce_core::config::VeloceConfig::data_dir().join("focus.json")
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

    pub fn start(&mut self, label: impl Into<String>, minutes: u32) -> FocusSession {
        let now = Utc::now();
        let session = FocusSession {
            label: label.into(),
            started_at: now,
            ends_at: now + Duration::minutes(minutes as i64),
            duration_minutes: minutes,
            active: true,
        };
        self.current = Some(session.clone());
        session
    }

    pub fn stop(&mut self, mark_completed: bool) -> Option<FocusSession> {
        let mut s = self.current.take()?;
        s.active = false;
        if mark_completed {
            self.completed_sessions += 1;
        }
        Some(s)
    }
}
