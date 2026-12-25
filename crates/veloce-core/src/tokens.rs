use crate::error::{Result, VeloceError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

pub const SYSTEM_TOKENS_PATH: &str = "/usr/share/veloceos/aether-tokens.json";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DesignTokens {
    pub meta: TokenMeta,
    pub colors: ColorTokens,
    pub glass: GlassTokens,
    pub radii: RadiiTokens,
    pub spacing: SpacingTokens,
    pub typography: TypographyTokens,
    pub icons: IconTokens,
    pub motion: MotionTokens,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TokenMeta {
    pub name: String,
    pub version: String,
    pub direction: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ColorTokens {
    pub brand: BrandColors,
    pub surface: SurfaceColors,
    pub accent: AccentColors,
    pub text: TextColors,
    pub status: StatusColors,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BrandColors {
    pub egyptian: String,
    pub egyptian_hi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SurfaceColors {
    pub void: String,
    pub base: String,
    pub elevated: String,
    pub stone_deep: String,
    pub stone: String,
    pub stone_mid_light: String,
    pub stone_light: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccentColors {
    pub scarlet: String,
    pub scarlet_hi: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextColors {
    pub primary: String,
    pub secondary: String,
    pub muted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatusColors {
    pub success: String,
    pub warning: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GlassTokens {
    pub panel_opacity: f32,
    pub overlay_opacity: f32,
    pub titlebar_opacity: f32,
    pub konsole_opacity: f32,
    pub blur_strength: u8,
    pub blur_noise: u8,
    pub rim_rgba: String,
    pub active_rim_rgba: String,
    pub shadow_rgba: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RadiiTokens {
    pub control: u16,
    pub window: u16,
    pub card: u16,
    pub dock: u16,
    pub pill: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpacingTokens {
    pub xs: u16,
    pub sm: u16,
    pub md: u16,
    pub lg: u16,
    pub xl: u16,
    pub xxl: u16,
    pub xxxl: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TypographyTokens {
    pub ui_family: String,
    pub ui_size_pt: u16,
    pub mono_family: String,
    pub mono_size_pt: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IconTokens {
    pub theme: String,
    pub emblem: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MotionTokens {
    pub kde_duration_factor: f32,
    pub micro_ms: u16,
    pub window_ms: u16,
    pub overlay_ms: u16,
    pub workspace_ms: u16,
    pub easing_standard: String,
    pub easing_spring: String,
}

impl DesignTokens {
    /// Load tokens from a JSON file path.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self> {
        let p = path.as_ref();
        let raw = fs::read_to_string(p).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })?;
        serde_json::from_str(&raw).map_err(|e| VeloceError::Serialization(e.to_string()))
    }

    /// Load system tokens from `/usr/share/veloceos/aether-tokens.json`, falling back
    /// to the exact compiled-in AETHER Glassmorphism defaults when running off-target.
    pub fn load_default() -> Self {
        Self::load_from_path(SYSTEM_TOKENS_PATH).unwrap_or_else(|_| Self::aether_default())
    }

    /// Embedded official AETHER Glassmorphism tokens (exact preserved palette).
    pub fn aether_default() -> Self {
        const EMBEDDED: &str = include_str!("../../../design-system/aether-tokens.json");
        serde_json::from_str(EMBEDDED).expect("embedded aether-tokens.json must be valid JSON")
    }
}
