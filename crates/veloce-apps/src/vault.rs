use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use veloce_core::error::{Result, VeloceError};

/// Veloce Vault — Protected user data index backed by OpenSSL AES-256-CBC/PBKDF2 (or GPG) on disk.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VaultItem {
    pub name: String,
    pub encrypted_file: PathBuf,
    pub created_at: DateTime<Utc>,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VaultIndex {
    pub items: Vec<VaultItem>,
}

pub fn default_vault_dir() -> PathBuf {
    veloce_core::config::VeloceConfig::data_dir().join("vault")
}

impl VaultIndex {
    pub fn load(vault_dir: &Path) -> Result<Self> {
        let p = vault_dir.join("index.json");
        if !p.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&p).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })?;
        serde_json::from_str(&raw).map_err(|e| VeloceError::Serialization(e.to_string()))
    }

    pub fn save(&self, vault_dir: &Path) -> Result<()> {
        fs::create_dir_all(vault_dir).map_err(|source| VeloceError::Io {
            path: vault_dir.display().to_string(),
            source,
        })?;
        let p = vault_dir.join("index.json");
        let raw = serde_json::to_string_pretty(self)
            .map_err(|e| VeloceError::Serialization(e.to_string()))?;
        fs::write(&p, raw).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })
    }

    /// Encrypt `src_file` into the vault using OpenSSL AES-256-CBC with PBKDF2.
    pub fn seal_file(
        &mut self,
        vault_dir: &Path,
        name: &str,
        src_file: &Path,
        passphrase: &str,
    ) -> Result<VaultItem> {
        if !src_file.is_file() {
            return Err(VeloceError::Config(format!(
                "source file not found: {}",
                src_file.display()
            )));
        }
        fs::create_dir_all(vault_dir).map_err(|source| VeloceError::Io {
            path: vault_dir.display().to_string(),
            source,
        })?;
        let safe_name: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();
        let dst = vault_dir.join(format!("{safe_name}.enc"));

        let status = Command::new("openssl")
            .args([
                "enc",
                "-aes-256-cbc",
                "-pbkdf2",
                "-salt",
                "-in",
                &src_file.display().to_string(),
                "-out",
                &dst.display().to_string(),
                "-pass",
                &format!("pass:{passphrase}"),
            ])
            .status()
            .map_err(|e| VeloceError::SystemCommand {
                command: "openssl".to_string(),
                reason: e.to_string(),
            })?;

        if !status.success() {
            return Err(VeloceError::SystemCommand {
                command: "openssl enc".to_string(),
                reason: format!("exited with {status}"),
            });
        }

        let size_bytes = fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
        let item = VaultItem {
            name: safe_name,
            encrypted_file: dst,
            created_at: Utc::now(),
            size_bytes,
        };
        self.items.retain(|i| i.name != item.name);
        self.items.push(item.clone());
        self.save(vault_dir)?;
        Ok(item)
    }
}
