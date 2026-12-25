use serde::{Deserialize, Serialize};
use veloce_core::config::VeloceConfig;
use veloce_core::tokens::DesignTokens;
use veloce_core::VeloceCore;

/// Veloce Studio — Unified configuration, theme & customization summary/export.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioSummary {
    pub theme_name: String,
    pub color_scheme: String,
    pub egyptian_blue: String,
    pub stone_surface: String,
    pub scarlet_accent: String,
    pub blur_enabled: bool,
    pub animation_mode: String,
    pub performance_profile: String,
    pub active_workspace: String,
    pub alias_count: usize,
    pub shortcut_override_count: usize,
}

impl StudioSummary {
    pub fn from_core(core: &VeloceCore) -> Self {
        Self::from_parts(&core.config, &core.tokens)
    }

    pub fn from_parts(config: &VeloceConfig, tokens: &DesignTokens) -> Self {
        Self {
            theme_name: config.appearance.theme.clone(),
            color_scheme: config.appearance.color_scheme.clone(),
            egyptian_blue: tokens.colors.brand.egyptian.clone(),
            stone_surface: tokens.colors.surface.base.clone(),
            scarlet_accent: tokens.colors.accent.scarlet.clone(),
            blur_enabled: config.appearance.blur_enabled,
            animation_mode: format!("{:?}", config.appearance.animation_mode),
            performance_profile: config.performance.profile.to_string(),
            active_workspace: config.workspaces.active_profile.clone(),
            alias_count: config.aliases.len(),
            shortcut_override_count: config.shortcuts.len(),
        }
    }
}
