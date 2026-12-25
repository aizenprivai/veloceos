use crate::error::{Result, VeloceError};
use crate::profiles::{AnimationMode, PerformanceProfile};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Unified VeloceOS user configuration stored at `~/.config/veloce/config.toml`.
/// Shared by `velo` CLI, Command Palette, Veloce Center, Veloce Overlay,
/// Veloce Settings, and all VeloceOS applications.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct VeloceConfig {
    pub appearance: AppearanceConfig,
    pub performance: PerformanceConfig,
    pub keyboard: KeyboardConfig,
    pub workspaces: WorkspacesConfig,
    /// User-defined application & command aliases (e.g., `browser = "firefox"`).
    pub aliases: BTreeMap<String, String>,
    /// Most recently launched application IDs (newest first, capped at 32).
    pub recent_apps: Vec<String>,
    /// Custom shortcut overrides keyed by action ID.
    pub shortcuts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppearanceConfig {
    pub theme: String,
    pub color_scheme: String,
    pub icon_theme: String,
    pub blur_enabled: bool,
    pub panel_opacity: f32,
    pub animation_mode: AnimationMode,
    pub night_light: bool,
    pub wallpaper: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct PerformanceConfig {
    pub profile: PerformanceProfile,
    pub adaptive_animations: bool,
    pub auto_eco_battery_percent: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct KeyboardConfig {
    pub layout: String,
    pub variant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct WorkspacesConfig {
    pub active_profile: String,
    pub auto_organize: bool,
    pub profiles: Vec<WorkspaceProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceProfile {
    pub id: String,
    pub name: String,
    pub performance_profile: PerformanceProfile,
    pub pinned_apps: Vec<String>,
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self {
            theme: "veloce-aether".to_string(),
            color_scheme: "VeloceAETHER".to_string(),
            icon_theme: "Papirus-Dark".to_string(),
            blur_enabled: true,
            panel_opacity: 0.72,
            animation_mode: AnimationMode::Kinetic,
            night_light: false,
            wallpaper: "/usr/share/backgrounds/veloceos/01-aether-horizon.png".to_string(),
        }
    }
}

impl Default for PerformanceConfig {
    fn default() -> Self {
        Self {
            profile: PerformanceProfile::Balanced,
            adaptive_animations: true,
            auto_eco_battery_percent: 20,
        }
    }
}

impl Default for KeyboardConfig {
    fn default() -> Self {
        Self {
            layout: "fr".to_string(),
            variant: String::new(),
        }
    }
}

impl Default for WorkspacesConfig {
    fn default() -> Self {
        Self {
            active_profile: "general".to_string(),
            auto_organize: false,
            profiles: vec![
                WorkspaceProfile {
                    id: "general".to_string(),
                    name: "General".to_string(),
                    performance_profile: PerformanceProfile::Balanced,
                    pinned_apps: vec![
                        "org.kde.dolphin".to_string(),
                        "org.kde.konsole".to_string(),
                        "firefox".to_string(),
                    ],
                },
                WorkspaceProfile {
                    id: "development".to_string(),
                    name: "Development".to_string(),
                    performance_profile: PerformanceProfile::Performance,
                    pinned_apps: vec![
                        "code".to_string(),
                        "org.kde.konsole".to_string(),
                        "firefox".to_string(),
                    ],
                },
                WorkspaceProfile {
                    id: "gaming".to_string(),
                    name: "Gaming".to_string(),
                    performance_profile: PerformanceProfile::Gaming,
                    pinned_apps: vec![],
                },
                WorkspaceProfile {
                    id: "productivity".to_string(),
                    name: "Productivity".to_string(),
                    performance_profile: PerformanceProfile::Balanced,
                    pinned_apps: vec![
                        "firefox".to_string(),
                        "org.kde.dolphin".to_string(),
                        "org.kde.okular".to_string(),
                    ],
                },
            ],
        }
    }
}

impl Default for VeloceConfig {
    fn default() -> Self {
        let mut aliases = BTreeMap::new();
        aliases.insert("terminal".to_string(), "org.kde.konsole".to_string());
        aliases.insert("files".to_string(), "org.kde.dolphin".to_string());
        aliases.insert("explorer".to_string(), "org.kde.dolphin".to_string());
        aliases.insert("browser".to_string(), "firefox".to_string());
        aliases.insert("settings".to_string(), "veloce-settings".to_string());
        aliases.insert("editor".to_string(), "code".to_string());

        Self {
            appearance: AppearanceConfig::default(),
            performance: PerformanceConfig::default(),
            keyboard: KeyboardConfig::default(),
            workspaces: WorkspacesConfig::default(),
            aliases,
            recent_apps: Vec::new(),
            shortcuts: BTreeMap::new(),
        }
    }
}

impl VeloceConfig {
    /// Default XDG config path (`~/.config/veloce/config.toml`).
    pub fn default_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("veloce")
            .join("config.toml")
    }

    /// Default XDG data directory (`~/.local/share/veloce`).
    pub fn data_dir() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("veloce")
    }

    /// Load configuration from `path`, returning defaults if the file does not exist yet.
    pub fn load_from(path: impl AsRef<Path>) -> Result<Self> {
        let p = path.as_ref();
        if !p.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(p).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })?;
        toml::from_str(&raw).map_err(|e| VeloceError::Config(e.to_string()))
    }

    /// Load configuration from the default XDG path.
    pub fn load() -> Result<Self> {
        Self::load_from(Self::default_path())
    }

    /// Persist configuration atomically to `path`.
    pub fn save_to(&self, path: impl AsRef<Path>) -> Result<()> {
        let p = path.as_ref();
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|source| VeloceError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        let content =
            toml::to_string_pretty(self).map_err(|e| VeloceError::Serialization(e.to_string()))?;
        let tmp = p.with_extension("toml.tmp");
        fs::write(&tmp, content).map_err(|source| VeloceError::Io {
            path: tmp.display().to_string(),
            source,
        })?;
        fs::rename(&tmp, p).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })?;
        Ok(())
    }

    /// Persist configuration to the default XDG path.
    pub fn save(&self) -> Result<()> {
        self.save_to(Self::default_path())
    }

    /// Record a launched application ID in recents (deduplicated, newest first, max 32).
    pub fn record_recent_app(&mut self, app_id: &str) {
        self.recent_apps.retain(|id| id != app_id);
        self.recent_apps.insert(0, app_id.to_string());
        self.recent_apps.truncate(32);
    }
}
