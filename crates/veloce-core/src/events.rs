use crate::error::{Result, VeloceError};
use crate::profiles::PerformanceProfile;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// System-wide events emitted by VeloceOS Core so CLI, Command Palette,
/// Veloce Center, Veloce Overlay, and Settings stay synchronized.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum VeloceEventKind {
    ConfigUpdated,
    ThemeChanged { theme: String },
    PerformanceProfileChanged { profile: PerformanceProfile },
    AppLaunched { app_id: String, pid: u32 },
    CommandExecuted { command: String, success: bool },
    WorkspaceProfileChanged { profile_id: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VeloceEvent {
    pub timestamp: DateTime<Utc>,
    pub kind: VeloceEventKind,
}

/// Append-only JSONL event log (`~/.local/share/veloce/events.jsonl`) with in-memory dispatch.
pub struct EventBus {
    log_path: Option<PathBuf>,
    listeners: Vec<Box<dyn Fn(&VeloceEvent) + Send + Sync>>,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(Some(crate::config::VeloceConfig::data_dir().join("events.jsonl")))
    }
}

impl EventBus {
    pub fn new(log_path: Option<PathBuf>) -> Self {
        Self {
            log_path,
            listeners: Vec::new(),
        }
    }

    pub fn subscribe<F>(&mut self, listener: F)
    where
        F: Fn(&VeloceEvent) + Send + Sync + 'static,
    {
        self.listeners.push(Box::new(listener));
    }

    pub fn publish(&self, kind: VeloceEventKind) -> Result<VeloceEvent> {
        let event = VeloceEvent {
            timestamp: Utc::now(),
            kind,
        };
        for listener in &self.listeners {
            listener(&event);
        }
        if let Some(ref path) = self.log_path {
            append_jsonl(path, &event)?;
        }
        Ok(event)
    }
}

fn append_jsonl(path: &Path, event: &VeloceEvent) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| VeloceError::Io {
            path: parent.display().to_string(),
            source,
        })?;
    }
    let line =
        serde_json::to_string(event).map_err(|e| VeloceError::Serialization(e.to_string()))?;
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|source| VeloceError::Io {
            path: path.display().to_string(),
            source,
        })?;
    writeln!(file, "{line}").map_err(|source| VeloceError::Io {
        path: path.display().to_string(),
        source,
    })?;
    Ok(())
}
