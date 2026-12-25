use crate::style;
use std::process::Command;
use veloce_core::VeloceCore;

/// Intelligent `velo ask <question>` handler.
/// Clearly distinguishes between locally available VeloceOS Core knowledge and
/// queries requiring a local Ollama LLM or external AI provider.
pub fn handle_ask(core: &VeloceCore, question: &str, force_ai: bool) -> i32 {
    let q = question.trim();
    if q.is_empty() {
        style::warn("Usage: velo ask [--ai] <question>");
        return 1;
    }

    if !force_ai {
        if let Some(local_answer) = answer_locally(core, q) {
            style::header("ASK [LOCAL — VeloceOS Core]");
            println!();
            for line in local_answer.lines() {
                println!("  {line}");
            }
            println!();
            println!(
                "  {}Source: local VeloceOS Core (no external AI provider contacted).{}",
                style::STONE,
                style::RESET
            );
            return 0;
        }
    }

    // Fall back to local Ollama (`veloce-ask`) if installed on Linux; otherwise report honestly
    if Command::new("ollama").arg("--version").output().is_ok() {
        style::header("ASK [LOCAL LLM — Ollama]");
        let status = Command::new("/usr/local/bin/veloce-ask")
            .arg(q)
            .status();
        return match status {
            Ok(s) if s.success() => 0,
            Ok(s) => s.code().unwrap_or(1),
            Err(e) => {
                style::err(&format!("Failed to invoke local Ollama helper: {e}"));
                1
            }
        };
    }

    style::header("ASK [REQUIRES AI PROVIDER]");
    println!();
    style::warn("No direct local VeloceOS Core answer matched this question, and no local Ollama runtime is available.");
    println!(
        "  {}Local topics I can answer offline:{} commands, shortcuts, theme/palette colors, performance profiles, system specs, config path.",
        style::EGYPTIAN,
        style::RESET
    );
    println!(
        "  {}For open-ended AI answers:{} install/start Ollama (`veloce llm pull qwen2.5-coder:7b`) or configure an external AI provider.",
        style::STONE,
        style::RESET
    );
    0
}

pub fn answer_locally(core: &VeloceCore, question: &str) -> Option<String> {
    let ql = question.to_lowercase();

    if ql.contains("color") || ql.contains("palette") || ql.contains("theme") || ql.contains("couleur") {
        let c = &core.tokens.colors;
        return Some(format!(
            "VeloceOS AETHER Glassmorphism Palette:\n\
             - Egyptian Blue : {} (highlight {})\n\
             - Stone Blue    : {} (void) -> {} (base) -> {} (elevated) -> {} (light)\n\
             - Scarlet       : {} (highlight {})\n\
             - Semantic      : Success {} | Warning {} | Error {}\n\
             Active theme in config: {} ({})",
            c.brand.egyptian,
            c.brand.egyptian_hi,
            c.surface.void,
            c.surface.base,
            c.surface.elevated,
            c.surface.stone_light,
            c.accent.scarlet,
            c.accent.scarlet_hi,
            c.status.success,
            c.status.warning,
            c.status.error,
            core.config.appearance.theme,
            core.config.appearance.color_scheme
        ));
    }

    if ql.contains("shortcut") || ql.contains("raccourci") || ql.contains("keybind") {
        return Some(
            "VeloceOS-KDE Default Shortcuts:\n\
             - Super+Space / Alt+Space : Veloce Command Palette\n\
             - Super+N                 : Veloce Center (Quick Settings & Notifications)\n\
             - Super+O                 : Veloce Overlay (Dynamic Top Island HUD)\n\
             - Super+W / Super+Return  : Konsole Terminal\n\
             - Super+E                 : Veloce Explorer (Dolphin)\n\
             - Super+B                 : Firefox\n\
             - Super+I                 : Veloce Settings\n\
             - Super+G                 : Performance / Gaming Mode\n\
             - Super+L                 : Lock Screen\n\
             - Super+Shift+S / Print   : Screenshot (Spectacle)"
                .to_string(),
        );
    }

    if ql.contains("command") || ql.contains("commande") || ql.contains("help") || ql.contains("velo") {
        let mut lines = vec!["Available `velo` commands (backed by VeloceOS Core):".to_string()];
        for cmd in core.registry.all() {
            lines.push(format!("- {:<10} : {}", cmd.name, cmd.summary));
        }
        return Some(lines.join("\n"));
    }

    if ql.contains("profile") || ql.contains("profil") || ql.contains("perf") || ql.contains("gaming") {
        return Some(format!(
            "Current performance profile: {}\n\
             Adaptive animations: {}\n\
             Available profiles: power-saver, balanced, performance, gaming\n\
             Switch with: velo perf set <profile>",
            core.config.performance.profile, core.config.performance.adaptive_animations
        ));
    }

    if ql.contains("config") || ql.contains("setting") || ql.contains("param") {
        return Some(format!(
            "Unified VeloceOS config path: {}\n\
             Keyboard layout: {} {}\n\
             Active workspace profile: {}",
            veloce_core::config::VeloceConfig::default_path().display(),
            core.config.keyboard.layout,
            core.config.keyboard.variant,
            core.config.workspaces.active_profile
        ));
    }

    if ql.contains("system") || ql.contains("os") || ql.contains("version") || ql.contains("kernel") {
        return Some(format!(
            "OS      : {} ({})\n\
             Kernel  : {}\n\
             Desktop : {} ({})\n\
             Host    : {}",
            core.identity.pretty_name,
            core.identity.build_id,
            core.identity.kernel,
            core.identity.desktop,
            core.identity.session_type,
            core.identity.hostname
        ));
    }

    None
}
