use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use veloce_core::error::{Result, VeloceError};

/// Veloce Sync — Real `rsync`-based synchronization profile configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncTarget {
    pub name: String,
    pub source: PathBuf,
    pub destination: String,
    pub delete_removed: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncConfig {
    pub targets: Vec<SyncTarget>,
}

impl SyncConfig {
    pub fn default_path() -> PathBuf {
        veloce_core::config::VeloceConfig::default_path()
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("sync.toml")
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path).map_err(|source| VeloceError::Io {
            path: path.display().to_string(),
            source,
        })?;
        toml::from_str(&raw).map_err(|e| VeloceError::Config(e.to_string()))
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| VeloceError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        let raw = toml::to_string_pretty(self)
            .map_err(|e| VeloceError::Serialization(e.to_string()))?;
        fs::write(path, raw).map_err(|source| VeloceError::Io {
            path: path.display().to_string(),
            source,
        })
    }
}

/// Execute a sync target using `rsync` (supports `--dry-run` for safe preview).
pub fn run_sync(target: &SyncTarget, dry_run: bool) -> Result<()> {
    let mut args = vec!["-avh".to_string(), "--progress".to_string()];
    if dry_run {
        args.push("--dry-run".to_string());
    }
    if target.delete_removed {
        args.push("--delete".to_string());
    }
    args.push(target.source.display().to_string());
    args.push(target.destination.clone());

    let status = Command::new("rsync")
        .args(&args)
        .status()
        .map_err(|e| VeloceError::SystemCommand {
            command: "rsync".to_string(),
            reason: e.to_string(),
        })?;

    if !status.success() {
        return Err(VeloceError::SystemCommand {
            command: "rsync".to_string(),
            reason: format!("exited with {status}"),
        });
    }
    Ok(())
}
