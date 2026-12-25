pub mod apps;
pub mod calc;
pub mod commands;
pub mod config;
pub mod diagnostics;
pub mod error;
pub mod events;
pub mod identity;
pub mod monitor;
pub mod profiles;
pub mod tokens;

use crate::apps::{AppEntry, MatchResult};
use crate::commands::CommandRegistry;
use crate::config::VeloceConfig;
use crate::error::Result;
use crate::events::EventBus;
use crate::identity::OsIdentity;
use crate::monitor::SystemSnapshot;
use crate::tokens::DesignTokens;

/// High-level facade for VeloceOS Core services.
/// Shared by `velo` CLI, Command Palette, Veloce Center, Veloce Overlay,
/// Veloce Settings, and all future VeloceOS applications.
pub struct VeloceCore {
    pub identity: OsIdentity,
    pub tokens: DesignTokens,
    pub config: VeloceConfig,
    pub registry: CommandRegistry,
    pub events: EventBus,
}

impl VeloceCore {
    /// Initialize VeloceOS Core using standard XDG paths.
    pub fn init() -> Result<Self> {
        Ok(Self {
            identity: OsIdentity::detect(),
            tokens: DesignTokens::load_default(),
            config: VeloceConfig::load()?,
            registry: CommandRegistry::with_builtins(),
            events: EventBus::default(),
        })
    }

    /// Discover installed `.desktop` applications dynamically.
    pub fn discover_apps(&self) -> Vec<AppEntry> {
        apps::discover_apps()
    }

    /// Resolve a user query against discovered apps using config aliases & recent usage.
    pub fn resolve_app(&self, query: &str, apps: &[AppEntry]) -> MatchResult {
        apps::resolve_app(query, apps, &self.config.aliases, &self.config.recent_apps)
    }

    /// Collect real, honest system & hardware telemetry.
    pub fn system_snapshot(&self) -> SystemSnapshot {
        SystemSnapshot::collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{discover_apps_in, parse_desktop_file, resolve_app, strip_desktop_field_codes};
    use crate::commands::{CommandHistory, CommandRegistry};
    use crate::events::{EventBus, VeloceEventKind};
    use crate::identity::parse_os_release;
    use crate::monitor::parse_proc_meminfo;
    use crate::profiles::{AnimationMode, PerformanceProfile};
    use std::fs;
    use std::sync::{Arc, Mutex};
    use tempfile::tempdir;

    #[test]
    fn embedded_tokens_preserve_exact_aether_palette() {
        let t = DesignTokens::aether_default();
        assert_eq!(t.colors.brand.egyptian, "#1034A6");
        assert_eq!(t.colors.brand.egyptian_hi, "#1B45C4");
        assert_eq!(t.colors.surface.void, "#080B12");
        assert_eq!(t.colors.surface.base, "#0E1523");
        assert_eq!(t.colors.surface.stone_light, "#5E7A99");
        assert_eq!(t.colors.accent.scarlet, "#E62E2D");
        assert_eq!(t.colors.status.success, "#38B28E");
        assert_eq!(t.colors.status.warning, "#E5A93C");
        assert_eq!(t.colors.status.error, "#E62E2D");
    }

    #[test]
    fn config_roundtrip_and_recent_apps() {
        let dir = tempdir().unwrap();
        let cfg_path = dir.path().join("config.toml");

        let mut cfg = VeloceConfig::default();
        cfg.record_recent_app("firefox");
        cfg.record_recent_app("org.kde.konsole");
        cfg.record_recent_app("firefox");
        assert_eq!(cfg.recent_apps, vec!["firefox", "org.kde.konsole"]);

        cfg.performance.profile = PerformanceProfile::Gaming;
        cfg.save_to(&cfg_path).unwrap();

        let loaded = VeloceConfig::load_from(&cfg_path).unwrap();
        assert_eq!(loaded, cfg);
    }

    #[test]
    fn desktop_discovery_and_intelligent_resolution() {
        let dir = tempdir().unwrap();
        fs::write(
            dir.path().join("firefox.desktop"),
            "[Desktop Entry]\nType=Application\nName=Firefox\nGenericName=Web Browser\nExec=firefox %u\nCategories=Network;WebBrowser;\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("org.kde.konsole.desktop"),
            "[Desktop Entry]\nType=Application\nName=Konsole\nGenericName=Terminal\nExec=konsole %U\nCategories=System;TerminalEmulator;\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("code.desktop"),
            "[Desktop Entry]\nType=Application\nName=Visual Studio Code\nExec=code --reuse-window %F\nCategories=Development;IDE;\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("hidden.desktop"),
            "[Desktop Entry]\nType=Application\nName=Hidden Helper\nExec=helper\nNoDisplay=true\n",
        )
        .unwrap();

        let apps = discover_apps_in(&[dir.path().to_path_buf()]);
        assert_eq!(apps.len(), 3);
        assert_eq!(strip_desktop_field_codes("code --reuse-window %F"), "code --reuse-window");

        let cfg = VeloceConfig::default();
        // Alias resolution: "browser" -> Firefox, "terminal" -> Konsole
        assert!(matches!(
            resolve_app("browser", &apps, &cfg.aliases, &[]),
            MatchResult::Exact(a) if a.id == "firefox"
        ));
        assert!(matches!(
            resolve_app("terminal", &apps, &cfg.aliases, &[]),
            MatchResult::Exact(a) if a.id == "org.kde.konsole"
        ));
        // Direct binary/ID match: "code" -> Visual Studio Code
        assert!(matches!(
            resolve_app("code", &apps, &cfg.aliases, &[]),
            MatchResult::Exact(a) if a.id == "code"
        ));
        // Missing app handled gracefully
        assert!(matches!(
            resolve_app("nonexistent-xyz-999", &apps, &cfg.aliases, &[]),
            MatchResult::NotFound { .. }
        ));
        assert!(parse_desktop_file(&dir.path().join("hidden.desktop")).is_none());
    }

    #[test]
    fn command_registry_and_history() {
        let reg = CommandRegistry::with_builtins();
        assert!(reg.resolve("launch").is_some());
        assert!(reg.resolve("ask").is_some());
        assert_eq!(reg.resolve("l").unwrap().name, "launch");
        assert!(reg.resolve("kill").unwrap().destructive);

        let hits = reg.search("snap");
        assert_eq!(hits[0].name, "snapshot");

        let dir = tempdir().unwrap();
        let hist_path = dir.path().join("history.json");
        let mut hist = CommandHistory::default();
        hist.record("launch", vec!["firefox".to_string()], true);
        hist.save_to(&hist_path).unwrap();
        let reloaded = CommandHistory::load_from(&hist_path).unwrap();
        assert_eq!(reloaded.entries.len(), 1);
        assert_eq!(reloaded.entries[0].command, "launch");
    }

    #[test]
    fn os_release_and_meminfo_parsers() {
        let rel = parse_os_release("NAME=\"VeloceOS\"\nID=veloceos\nBUILD_ID=6.0-aether-kde\n");
        assert_eq!(rel.get("NAME").map(String::as_str), Some("VeloceOS"));
        assert_eq!(rel.get("ID").map(String::as_str), Some("veloceos"));

        let mem = parse_proc_meminfo("MemTotal:       24576000 kB\nMemFree:         8000000 kB\nMemAvailable:   16384000 kB\n").unwrap();
        assert_eq!(mem.total_kib, 24_576_000);
        assert_eq!(mem.available_kib, 16_384_000);
        assert_eq!(mem.used_kib, 8_192_000);
    }

    #[test]
    fn performance_profiles_and_event_bus() {
        assert_eq!("game".parse::<PerformanceProfile>().unwrap(), PerformanceProfile::Gaming);
        assert_eq!(PerformanceProfile::Gaming.recommended_animation_mode(), AnimationMode::Off);
        assert_eq!(PerformanceProfile::Balanced.recommended_animation_mode(), AnimationMode::Kinetic);
        assert_eq!(AnimationMode::Kinetic.kde_duration_factor(), "0.65");

        let dir = tempdir().unwrap();
        let log_path = dir.path().join("events.jsonl");
        let received = Arc::new(Mutex::new(Vec::new()));
        let rec_clone = Arc::clone(&received);

        let mut bus = EventBus::new(Some(log_path.clone()));
        bus.subscribe(move |ev| rec_clone.lock().unwrap().push(ev.kind.clone()));
        bus.publish(VeloceEventKind::PerformanceProfileChanged {
            profile: PerformanceProfile::Gaming,
        })
        .unwrap();

        assert_eq!(received.lock().unwrap().len(), 1);
        let raw = fs::read_to_string(&log_path).unwrap();
        assert!(raw.contains("performance_profile_changed"));
    }

    #[test]
    fn math_evaluator_handles_expressions_safely() {
        assert_eq!(calc::evaluate_math("2 + 3 * 4"), Some(14.0));
        assert_eq!(calc::evaluate_math("(24 - 4) / 5"), Some(4.0));
        assert_eq!(calc::evaluate_math("-10 + 2.5"), Some(-7.5));
        assert_eq!(calc::evaluate_math("10 / 0"), None);
        assert_eq!(calc::evaluate_math("firefox"), None);
        assert_eq!(calc::evaluate_math("2026"), None);
    }

    #[test]
    fn diagnostics_startup_storage_and_flatpak_parsers() {
        let blame = "2.410s NetworkManager-wait-online.service\n850ms docker.service\n120ms systemd-journald.service\n";
        let units = diagnostics::parse_systemd_blame(blame, 5);
        assert_eq!(units.len(), 3);
        assert_eq!(units[0].unit, "NetworkManager-wait-online.service");
        assert_eq!(units[0].duration_ms, 2410);
        assert!(units[0].hint.is_some());
        assert!(units[1].hint.is_some());
        assert!(units[2].hint.is_none());

        let dir = tempdir().unwrap();
        fs::write(dir.path().join("big.bin"), vec![0u8; 4096]).unwrap();
        fs::write(dir.path().join("small.txt"), b"hi").unwrap();
        let report = diagnostics::analyze_storage(dir.path(), 5);
        assert_eq!(report.total_bytes, 4098);
        assert_eq!(report.largest_items[0].bytes, 4096);

        let perms_raw = "[Context]\nshared=network;ipc;\nsockets=wayland;pulseaudio;\nfilesystems=home;\n";
        let perms = diagnostics::parse_flatpak_permissions("org.mozilla.firefox", perms_raw);
        assert_eq!(perms.app_id, "org.mozilla.firefox");
        assert_eq!(perms.sections.get("Context").unwrap().len(), 3);
    }
}
