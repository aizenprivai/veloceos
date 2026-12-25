use veloce_core::apps::{search_apps, ScoredApp};
use veloce_core::VeloceCore;

/// Veloce Hub — Unified application discovery powered by VeloceOS Core.
pub fn search_installed(core: &VeloceCore, query: &str) -> Vec<ScoredApp> {
    let apps = core.discover_apps();
    search_apps(query, &apps, &core.config.aliases, &core.config.recent_apps)
}
