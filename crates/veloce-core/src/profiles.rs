use crate::error::{Result, VeloceError};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::process::Command;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PerformanceProfile {
    PowerSaver,
    Balanced,
    Performance,
    Gaming,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum AnimationMode {
    Kinetic,
    Reduced,
    Off,
}

impl PerformanceProfile {
    /// Corresponding `powerprofilesctl` backend profile name.
    pub fn power_daemon_name(self) -> &'static str {
        match self {
            Self::PowerSaver => "power-saver",
            Self::Balanced => "balanced",
            Self::Performance | Self::Gaming => "performance",
        }
    }

    /// Recommended KDE animation mode when adaptive animations are enabled.
    pub fn recommended_animation_mode(self) -> AnimationMode {
        match self {
            Self::PowerSaver => AnimationMode::Reduced,
            Self::Balanced | Self::Performance => AnimationMode::Kinetic,
            Self::Gaming => AnimationMode::Off,
        }
    }

    /// Whether KWin frosted blur should stay active for this profile.
    pub fn recommended_blur(self) -> bool {
        !matches!(self, Self::Gaming | Self::PowerSaver)
    }
}

impl AnimationMode {
    /// Value written to `kdeglobals` `[KDE] AnimationDurationFactor`.
    pub fn kde_duration_factor(self) -> &'static str {
        match self {
            Self::Kinetic => "0.65",
            Self::Reduced => "0.35",
            Self::Off => "0",
        }
    }
}

impl fmt::Display for PerformanceProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PowerSaver => write!(f, "power-saver"),
            Self::Balanced => write!(f, "balanced"),
            Self::Performance => write!(f, "performance"),
            Self::Gaming => write!(f, "gaming"),
        }
    }
}

impl FromStr for PerformanceProfile {
    type Err = VeloceError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_lowercase().as_str() {
            "power-saver" | "eco" | "saver" => Ok(Self::PowerSaver),
            "balanced" | "normal" => Ok(Self::Balanced),
            "performance" | "perf" => Ok(Self::Performance),
            "gaming" | "game" | "boost" => Ok(Self::Gaming),
            other => Err(VeloceError::Config(format!(
                "unknown performance profile '{other}' (expected: power-saver, balanced, performance, gaming)"
            ))),
        }
    }
}

/// Apply a performance profile to `powerprofilesctl` and (optionally) KWin/KDE.
pub fn apply_performance_profile(profile: PerformanceProfile, adaptive_animations: bool) -> Result<()> {
    let status = Command::new("powerprofilesctl")
        .args(["set", profile.power_daemon_name()])
        .status()
        .map_err(|e| VeloceError::SystemCommand {
            command: "powerprofilesctl".to_string(),
            reason: e.to_string(),
        })?;

    if !status.success() {
        return Err(VeloceError::SystemCommand {
            command: format!("powerprofilesctl set {}", profile.power_daemon_name()),
            reason: format!("exited with {status}"),
        });
    }

    if adaptive_animations {
        let _ = apply_kde_motion(profile.recommended_animation_mode(), profile.recommended_blur());
    }
    Ok(())
}

/// Apply KDE Plasma 6 animation factor and KWin blur state via `kwriteconfig6` + `qdbus6`.
pub fn apply_kde_motion(mode: AnimationMode, blur_enabled: bool) -> Result<()> {
    let _ = Command::new("kwriteconfig6")
        .args([
            "--file",
            "kdeglobals",
            "--group",
            "KDE",
            "--key",
            "AnimationDurationFactor",
            mode.kde_duration_factor(),
        ])
        .status();

    let _ = Command::new("kwriteconfig6")
        .args([
            "--file",
            "kwinrc",
            "--group",
            "Plugins",
            "--key",
            "blurEnabled",
            if blur_enabled { "true" } else { "false" },
        ])
        .status();

    for qdb in ["qdbus6", "qdbus-qt6", "qdbus"] {
        if Command::new(qdb)
            .args(["org.kde.KWin", "/KWin", "reconfigure"])
            .status()
            .is_ok()
        {
            break;
        }
    }
    Ok(())
}
