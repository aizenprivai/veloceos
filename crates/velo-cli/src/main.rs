mod ask;
mod style;

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use veloce_core::apps::{launch_app, search_apps, AppEntry, MatchResult};
use veloce_core::commands::CommandHistory;
use veloce_core::events::VeloceEventKind;
use veloce_core::monitor::MetricValue;
use veloce_core::profiles::{apply_kde_motion, apply_performance_profile, AnimationMode, PerformanceProfile};
use veloce_core::VeloceCore;

#[derive(Parser)]
#[command(
    name = "velo",
    version,
    about = "VeloceOS unified command-line interface (powered by VeloceOS Core)",
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Intelligently discover and launch an installed application
    #[command(visible_alias = "l")]
    Launch {
        /// Application name, alias, category, or fuzzy query
        app: String,
        /// Additional arguments passed to the application
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
        /// Dry run: resolve the application without launching it
        #[arg(long)]
        dry_run: bool,
    },

    /// Open a file or directory using the system default handler
    #[command(visible_alias = "o")]
    Open { path: PathBuf },

    /// Execute a supported Veloce or system command
    #[command(visible_alias = "r")]
    Run {
        command: String,
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Search applications, Veloce commands, and current-directory files
    #[command(visible_alias = "s")]
    Search { query: String },

    /// Locate an installed application (.desktop entry and executable)
    #[command(visible_alias = "which")]
    Where { app: String },

    /// Safely terminate matching application processes (asks confirmation)
    Kill {
        app: String,
        /// Skip interactive confirmation prompt
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// View Veloce command execution history
    #[command(visible_alias = "hist")]
    History {
        #[arg(short = 'n', long, default_value_t = 20)]
        limit: usize,
    },

    /// Display VeloceOS identity and live hardware summary
    #[command(visible_alias = "info")]
    Sys {
        /// Output machine-readable JSON
        #[arg(long)]
        json: bool,
    },

    /// Inspect or switch VeloceOS performance profiles
    #[command(visible_alias = "game")]
    Perf {
        /// Action: status | set
        #[arg(default_value = "status")]
        action: String,
        /// Profile name for `set`: power-saver | balanced | performance | gaming
        profile: Option<String>,
    },

    /// Live hardware telemetry snapshot (or interactive btop/htop)
    #[command(visible_alias = "mon")]
    Monitor {
        /// Print a single telemetry snapshot and exit
        #[arg(long)]
        once: bool,
    },

    /// Inspect and manage systemd services
    #[command(visible_alias = "svc")]
    Services {
        #[arg(default_value = "list")]
        action: String,
        unit: Option<String>,
    },

    /// Inspect connected PCI, USB, GPU and block hardware
    Devices,

    /// Inspect network interfaces and connectivity
    #[command(visible_alias = "network")]
    Net {
        #[arg(default_value = "status")]
        action: String,
    },

    /// Inspect active network listeners and open ports
    Ports,

    /// Run safe Arch + Snapper + Flatpak system update
    Update,

    /// Run safe cache, orphan and journal cleanup (asks confirmation)
    Clean {
        #[arg(short = 'y', long)]
        yes: bool,
    },

    /// Package management helper (search, install, remove, list, orphans)
    Pkg {
        action: String,
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Manage Btrfs Snapper snapshots (list, create, diff, rollback)
    #[command(visible_alias = "snap")]
    Snapshot {
        #[arg(default_value = "list")]
        action: String,
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Manage VeloceOS AETHER theme and inspect centralized design tokens
    Theme {
        /// Action: status | tokens | apply
        #[arg(default_value = "status")]
        action: String,
        value: Option<String>,
    },

    /// Inspect or configure KDE Plasma 6 desktop settings
    Desktop {
        /// Action: status | blur | animations | nightlight | keymap
        #[arg(default_value = "status")]
        action: String,
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Manage custom `velo` application aliases
    Alias {
        /// Action: list | set | remove
        #[arg(default_value = "list")]
        action: String,
        name: Option<String>,
        target: Option<String>,
    },

    /// Answer questions about VeloceOS (local Core knowledge or external/Ollama AI)
    Ask {
        /// Bypass local VeloceOS Core knowledge and query AI provider directly
        #[arg(long)]
        ai: bool,
        #[arg(trailing_var_arg = true)]
        question: Vec<String>,
    },

    /// Manage Smart Workspaces profiles (list, status, switch)
    Workspace {
        /// Action: status | list | switch
        #[arg(default_value = "status")]
        action: String,
        profile_id: Option<String>,
    },

    /// Machine-readable JSON bridge for Veloce Command Palette, Center, Overlay & Settings
    Bridge {
        /// Action: search | state
        action: String,
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Generate shell completion scripts (zsh, bash, fish)
    Completions { shell: Shell },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut core = match VeloceCore::init() {
        Ok(c) => c,
        Err(e) => {
            style::err(&format!("Failed to initialize VeloceOS Core: {e}"));
            return ExitCode::FAILURE;
        }
    };

    let hist_path = CommandHistory::default_path();
    let mut history = CommandHistory::load_from(&hist_path).unwrap_or_default();
    let (cmd_name, cmd_args) = summarize_command(&cli.command);

    let code = dispatch(&mut core, &history, cli.command);

    // Record history for non-completion commands
    if cmd_name != "completions" {
        history.record(&cmd_name, cmd_args, code == 0);
        let _ = history.save_to(&hist_path);
        let _ = core.events.publish(VeloceEventKind::CommandExecuted {
            command: cmd_name,
            success: code == 0,
        });
    }

    if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(code as u8)
    }
}

fn dispatch(core: &mut VeloceCore, history: &CommandHistory, cmd: Commands) -> i32 {
    match cmd {
        Commands::Launch { app, args, dry_run } => cmd_launch(core, &app, &args, dry_run),
        Commands::Open { path } => cmd_open(&path),
        Commands::Run { command, args } => run_passthrough(&command, &args),
        Commands::Search { query } => cmd_search(core, &query),
        Commands::Where { app } => cmd_where(core, &app),
        Commands::Kill { app, yes } => cmd_kill(&app, yes),
        Commands::History { limit } => cmd_history(history, limit),
        Commands::Sys { json } => cmd_sys(core, json),
        Commands::Perf { action, profile } => cmd_perf(core, &action, profile.as_deref()),
        Commands::Monitor { once } => cmd_monitor(core, once),
        Commands::Services { action, unit } => cmd_services(&action, unit.as_deref()),
        Commands::Devices => cmd_devices(core),
        Commands::Net { action } => cmd_net(&action),
        Commands::Ports => run_passthrough("ss", &["-tulnp".to_string()]),
        Commands::Update => run_passthrough("/usr/local/bin/veloce-update", &[]),
        Commands::Clean { yes } => {
            if !yes && !confirm("Clean pacman cache, orphans, journals and unused Flatpaks?") {
                style::warn("Cleanup cancelled.");
                return 0;
            }
            run_passthrough("/usr/local/bin/veloce-clean", &[])
        }
        Commands::Pkg { action, args } => {
            let mut full = vec!["pkg".to_string(), action];
            full.extend(args);
            run_passthrough("/usr/local/bin/veloce", &full)
        }
        Commands::Snapshot { action, args } => {
            let mut full = vec![action];
            full.extend(args);
            run_passthrough("/usr/local/bin/veloce-snapshot", &full)
        }
        Commands::Theme { action, value } => cmd_theme(core, &action, value.as_deref()),
        Commands::Desktop { action, args } => cmd_desktop(core, &action, &args),
        Commands::Alias { action, name, target } => {
            cmd_alias(core, &action, name.as_deref(), target.as_deref())
        }
        Commands::Ask { ai, question } => ask::handle_ask(core, &question.join(" "), ai),
        Commands::Workspace { action, profile_id } => cmd_workspace(core, &action, profile_id.as_deref()),
        Commands::Bridge { action, args } => cmd_bridge(core, &action, &args),
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            generate(shell, &mut cmd, "velo", &mut io::stdout());
            0
        }
    }
}

fn cmd_launch(core: &mut VeloceCore, query: &str, args: &[String], dry_run: bool) -> i32 {
    let apps = core.discover_apps();
    match core.resolve_app(query, &apps) {
        MatchResult::Exact(app) => execute_app_launch(core, &app, args, dry_run),
        MatchResult::Ambiguous(candidates) => {
            style::header(&format!("LAUNCH // AMBIGUOUS '{query}'"));
            for (i, sc) in candidates.iter().enumerate() {
                println!(
                    "  {}[{}]{} {} {}({} — {}){}",
                    style::EGYPTIAN,
                    i + 1,
                    style::RESET,
                    sc.app.name,
                    style::STONE,
                    sc.app.id,
                    sc.match_reason,
                    style::RESET
                );
            }
            print!("\n  Select [1-{}] (or Enter to cancel): ", candidates.len());
            let _ = io::stdout().flush();
            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_ok() {
                if let Ok(idx) = input.trim().parse::<usize>() {
                    if idx >= 1 && idx <= candidates.len() {
                        return execute_app_launch(core, &candidates[idx - 1].app, args, dry_run);
                    }
                }
            }
            style::warn("Launch cancelled.");
            0
        }
        MatchResult::NotFound { suggestions } => {
            style::err(&format!("No installed application matched '{query}'."));
            if !suggestions.is_empty() {
                println!("  {}Did you mean:{}", style::STONE, style::RESET);
                for sc in suggestions {
                    println!("    - {} ({})", sc.app.name, sc.app.id);
                }
            }
            1
        }
    }
}

fn execute_app_launch(core: &mut VeloceCore, app: &AppEntry, args: &[String], dry_run: bool) -> i32 {
    if dry_run {
        style::ok(&format!("Resolved: {} ({}) -> {}", app.name, app.id, app.exec));
        return 0;
    }
    match launch_app(app, args) {
        Ok(pid) => {
            core.config.record_recent_app(&app.id);
            let _ = core.config.save();
            let _ = core.events.publish(VeloceEventKind::AppLaunched {
                app_id: app.id.clone(),
                pid,
            });
            style::ok(&format!("Launched {} (PID {pid})", app.name));
            0
        }
        Err(e) => {
            style::err(&format!("{e}"));
            1
        }
    }
}

fn cmd_open(path: &PathBuf) -> i32 {
    if !path.exists() {
        style::err(&format!("Path does not exist: {}", path.display()));
        return 1;
    }
    let opener = if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    match Command::new(opener).arg(path).spawn() {
        Ok(_) => {
            style::ok(&format!("Opened {}", path.display()));
            0
        }
        Err(e) => {
            style::err(&format!("Failed to open {}: {e}", path.display()));
            1
        }
    }
}

fn cmd_search(core: &VeloceCore, query: &str) -> i32 {
    style::header(&format!("SEARCH // '{query}'"));
    let apps = core.discover_apps();
    let app_hits = search_apps(query, &apps, &core.config.aliases, &core.config.recent_apps);
    let cmd_hits = core.registry.search(query);

    println!("\n  {}Commands ({}):{}", style::EGYPTIAN, cmd_hits.len().min(6), style::RESET);
    if cmd_hits.is_empty() {
        println!("    {}(none){}", style::STONE, style::RESET);
    } else {
        for c in cmd_hits.iter().take(6) {
            println!("    {:<12} {}{}{}", c.name, style::STONE, c.summary, style::RESET);
        }
    }

    println!("\n  {}Applications ({}):{}", style::EGYPTIAN, app_hits.len().min(6), style::RESET);
    if app_hits.is_empty() {
        println!("    {}(none discovered){}", style::STONE, style::RESET);
    } else {
        for sc in app_hits.iter().take(6) {
            println!("    {:<22} {}[{}]{}", sc.app.name, style::STONE, sc.app.id, style::RESET);
        }
    }
    0
}

fn cmd_where(core: &VeloceCore, query: &str) -> i32 {
    let apps = core.discover_apps();
    match core.resolve_app(query, &apps) {
        MatchResult::Exact(app) => {
            style::header(&format!("WHERE // {}", app.name));
            style::kv("Desktop ID", &app.id);
            style::kv("Desktop File", &app.desktop_file.display().to_string());
            style::kv("Exec", &app.exec);
            0
        }
        MatchResult::Ambiguous(list) => {
            style::warn(&format!("Multiple matches for '{query}':"));
            for sc in list {
                println!("  - {} ({}) -> {}", sc.app.name, sc.app.id, sc.app.exec);
            }
            0
        }
        MatchResult::NotFound { .. } => {
            style::err(&format!("Application '{query}' not found in desktop entries."));
            1
        }
    }
}

fn cmd_kill(app: &str, yes: bool) -> i32 {
    if !yes && !confirm(&format!("Terminate processes matching '{app}'?")) {
        style::warn("Cancelled.");
        return 0;
    }
    run_passthrough("pkill", &["-f".to_string(), app.to_string()])
}

fn cmd_history(history: &CommandHistory, limit: usize) -> i32 {
    style::header("COMMAND HISTORY");
    if history.entries.is_empty() {
        println!("  {}(no commands recorded yet){}", style::STONE, style::RESET);
        return 0;
    }
    let start = history.entries.len().saturating_sub(limit);
    for e in &history.entries[start..] {
        let status = if e.success {
            format!("{}✓{}", style::SUCCESS, style::RESET)
        } else {
            format!("{}✗{}", style::SCARLET, style::RESET)
        };
        println!(
            "  {} {} {}{} {}",
            e.timestamp.format("%Y-%m-%d %H:%M:%S"),
            status,
            style::TEXT,
            e.command,
            e.args.join(" ")
        );
    }
    0
}

fn cmd_sys(core: &VeloceCore, as_json: bool) -> i32 {
    let snap = core.system_snapshot();
    if as_json {
        let payload = serde_json::json!({
            "identity": core.identity,
            "telemetry": snap,
            "performance_profile": core.config.performance.profile,
            "theme": core.config.appearance.theme,
        });
        println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
        return 0;
    }

    style::header("SYSTEM IDENTITY & TELEMETRY");
    style::kv("OS", &core.identity.pretty_name);
    style::kv("Build", &core.identity.build_id);
    style::kv("Kernel", &core.identity.kernel);
    style::kv("Desktop", &format!("{} ({})", core.identity.desktop, core.identity.session_type));
    style::kv("Hostname", &core.identity.hostname);
    style::kv("CPU Cores", &snap.cpu_cores.to_string());

    match &snap.cpu_model {
        MetricValue::Available(m) => style::kv("CPU Model", m),
        MetricValue::Unavailable(r) => style::kv("CPU Model", &format!("Unavailable ({r})")),
    }
    match &snap.memory {
        MetricValue::Available(mem) => style::kv(
            "Memory",
            &format!(
                "{:.1} GiB / {:.1} GiB ({:.0}% used)",
                mem.used_kib as f64 / 1_048_576.0,
                mem.total_kib as f64 / 1_048_576.0,
                mem.used_percent
            ),
        ),
        MetricValue::Unavailable(r) => style::kv("Memory", &format!("Unavailable ({r})")),
    }
    style::kv("Perf Profile", &core.config.performance.profile.to_string());
    style::kv("Theme", &core.config.appearance.theme);
    0
}

fn cmd_perf(core: &mut VeloceCore, action: &str, profile: Option<&str>) -> i32 {
    match action {
        "status" => {
            style::header("PERFORMANCE PROFILE");
            style::kv("Active", &core.config.performance.profile.to_string());
            style::kv(
                "Adaptive Anim",
                if core.config.performance.adaptive_animations { "enabled" } else { "disabled" },
            );
            style::kv("Recommended", &format!("{:?}", core.config.performance.profile.recommended_animation_mode()));
            0
        }
        "set" => {
            let Some(raw) = profile else {
                style::err("Usage: velo perf set <power-saver|balanced|performance|gaming>");
                return 1;
            };
            let parsed: PerformanceProfile = match raw.parse() {
                Ok(p) => p,
                Err(e) => {
                    style::err(&e.to_string());
                    return 1;
                }
            };
            core.config.performance.profile = parsed;
            let _ = core.config.save();
            let _ = core.events.publish(VeloceEventKind::PerformanceProfileChanged { profile: parsed });
            match apply_performance_profile(parsed, core.config.performance.adaptive_animations) {
                Ok(()) => style::ok(&format!("Performance profile applied: {parsed}")),
                Err(e) => style::warn(&format!("Saved '{parsed}' to Veloce config (system daemon skipped: {e})")),
            }
            0
        }
        other => {
            style::err(&format!("Unknown perf action '{other}' (expected: status, set)"));
            1
        }
    }
}

fn cmd_monitor(core: &VeloceCore, once: bool) -> i32 {
    if !once && Command::new("btop").arg("--version").output().is_ok() {
        return run_passthrough("btop", &[]);
    }
    let snap = core.system_snapshot();
    style::header("LIVE HARDWARE MONITOR");
    cmd_sys(core, false);
    match &snap.thermals {
        MetricValue::Available(zones) => {
            for z in zones.iter().take(6) {
                style::kv(&format!("Temp ({})", z.zone), &format!("{:.1} °C", z.celsius));
            }
        }
        MetricValue::Unavailable(r) => style::kv("Thermals", &format!("Unavailable ({r})")),
    }
    if !snap.drm_devices.is_empty() {
        style::kv("GPU DRM Nodes", &snap.drm_devices.join(", "));
    }
    for b in &snap.batteries {
        style::kv(&format!("Battery {}", b.name), &format!("{}% ({})", b.capacity_percent, b.status));
    }
    0
}

fn cmd_services(action: &str, unit: Option<&str>) -> i32 {
    match action {
        "list" => run_passthrough("systemctl", &["--type=service".to_string(), "--state=running".to_string(), "--no-pager".to_string()]),
        "status" | "start" | "stop" | "restart" => {
            let Some(u) = unit else {
                style::err(&format!("Usage: velo services {action} <unit>"));
                return 1;
            };
            if action == "status" {
                run_passthrough("systemctl", &["status".to_string(), u.to_string(), "--no-pager".to_string()])
            } else {
                run_passthrough("sudo", &["systemctl".to_string(), action.to_string(), u.to_string()])
            }
        }
        other => {
            style::err(&format!("Unknown services action '{other}'"));
            1
        }
    }
}

fn cmd_devices(core: &VeloceCore) -> i32 {
    style::header("CONNECTED HARDWARE");
    let snap = core.system_snapshot();
    if !snap.drm_devices.is_empty() {
        style::kv("DRM GPUs", &snap.drm_devices.join(", "));
    }
    let _ = run_passthrough("lsblk", &["-o".to_string(), "NAME,SIZE,TYPE,FSTYPE,MOUNTPOINTS".to_string()]);
    0
}

fn cmd_net(action: &str) -> i32 {
    if action == "wifi" {
        return run_passthrough("/usr/local/bin/veloce-wifi", &[]);
    }
    run_passthrough("nmcli", &["device".to_string(), "status".to_string()])
}

fn cmd_theme(core: &mut VeloceCore, action: &str, value: Option<&str>) -> i32 {
    match action {
        "status" => {
            style::header("AETHER THEME STATUS");
            style::kv("Theme", &core.config.appearance.theme);
            style::kv("Color Scheme", &core.config.appearance.color_scheme);
            style::kv("Icon Theme", &core.config.appearance.icon_theme);
            style::kv("Frosted Blur", if core.config.appearance.blur_enabled { "enabled" } else { "disabled" });
            style::kv("Animation", &format!("{:?}", core.config.appearance.animation_mode));
            0
        }
        "tokens" => {
            let c = &core.tokens.colors;
            style::header("AETHER DESIGN TOKENS");
            style::swatch(&c.brand.egyptian, "Egyptian Blue (Primary Identity)");
            style::swatch(&c.brand.egyptian_hi, "Egyptian Blue Highlight");
            style::swatch(&c.surface.void, "Stone Blue — Void");
            style::swatch(&c.surface.base, "Stone Blue — Base Surface");
            style::swatch(&c.surface.elevated, "Stone Blue — Elevated Glass");
            style::swatch(&c.surface.stone, "Stone Blue — Mid Border");
            style::swatch(&c.surface.stone_light, "Stone Blue — Muted Light");
            style::swatch(&c.accent.scarlet, "Scarlet (Focal Accent / Error)");
            style::swatch(&c.status.success, "Semantic Success");
            style::swatch(&c.status.warning, "Semantic Warning");
            0
        }
        "apply" => {
            let target = value.unwrap_or("veloce-aether");
            core.config.appearance.theme = target.to_string();
            let _ = core.config.save();
            let _ = core.events.publish(VeloceEventKind::ThemeChanged {
                theme: target.to_string(),
            });
            style::ok(&format!("Theme set to '{target}' in VeloceOS Core config."));
            0
        }
        other => {
            style::err(&format!("Unknown theme action '{other}' (expected: status, tokens, apply)"));
            1
        }
    }
}

fn cmd_desktop(core: &mut VeloceCore, action: &str, args: &[String]) -> i32 {
    match action {
        "status" => {
            style::header("DESKTOP CONFIGURATION (KDE PLASMA 6)");
            style::kv("Layout", "Single floating bottom dock (frosted glass)");
            style::kv("Blur", if core.config.appearance.blur_enabled { "on" } else { "off" });
            style::kv("Animations", &format!("{:?}", core.config.appearance.animation_mode));
            style::kv("Night Light", if core.config.appearance.night_light { "on" } else { "off" });
            style::kv("Keyboard", &format!("{} {}", core.config.keyboard.layout, core.config.keyboard.variant));
            style::kv("Workspace", &core.config.workspaces.active_profile);
            0
        }
        "blur" => {
            let enable = matches!(args.first().map(String::as_str), Some("on" | "true" | "1"));
            core.config.appearance.blur_enabled = enable;
            let _ = core.config.save();
            let _ = apply_kde_motion(core.config.appearance.animation_mode, enable);
            style::ok(&format!("Frosted blur set to: {}", if enable { "on" } else { "off" }));
            0
        }
        "animations" => {
            let mode = match args.first().map(String::as_str) {
                Some("kinetic") => AnimationMode::Kinetic,
                Some("reduced") => AnimationMode::Reduced,
                Some("off") => AnimationMode::Off,
                _ => {
                    style::err("Usage: velo desktop animations <kinetic|reduced|off>");
                    return 1;
                }
            };
            core.config.appearance.animation_mode = mode;
            let _ = core.config.save();
            let _ = apply_kde_motion(mode, core.config.appearance.blur_enabled);
            style::ok(&format!("Animation mode set to: {mode:?}"));
            0
        }
        "nightlight" => {
            let sub = args.first().map(String::as_str).unwrap_or("toggle");
            run_passthrough("/usr/local/bin/veloce-nightlight", &[sub.to_string()])
        }
        "keymap" => run_passthrough("/usr/local/bin/veloce-keymap", args),
        other => {
            style::err(&format!("Unknown desktop action '{other}'"));
            1
        }
    }
}

fn cmd_alias(core: &mut VeloceCore, action: &str, name: Option<&str>, target: Option<&str>) -> i32 {
    match action {
        "list" => {
            style::header("APPLICATION ALIASES");
            for (k, v) in &core.config.aliases {
                style::kv(k, v);
            }
            0
        }
        "set" => {
            let (Some(n), Some(t)) = (name, target) else {
                style::err("Usage: velo alias set <name> <app-id>");
                return 1;
            };
            core.config.aliases.insert(n.to_lowercase(), t.to_string());
            let _ = core.config.save();
            style::ok(&format!("Alias set: {n} -> {t}"));
            0
        }
        "remove" => {
            let Some(n) = name else {
                style::err("Usage: velo alias remove <name>");
                return 1;
            };
            if core.config.aliases.remove(&n.to_lowercase()).is_some() {
                let _ = core.config.save();
                style::ok(&format!("Alias removed: {n}"));
                0
            } else {
                style::warn(&format!("Alias '{n}' not found."));
                1
            }
        }
        other => {
            style::err(&format!("Unknown alias action '{other}'"));
            1
        }
    }
}

fn cmd_workspace(core: &mut VeloceCore, action: &str, profile_id: Option<&str>) -> i32 {
    match action {
        "status" => {
            style::header("SMART WORKSPACES");
            style::kv("Active Profile", &core.config.workspaces.active_profile);
            style::kv(
                "Auto Organize",
                if core.config.workspaces.auto_organize { "enabled" } else { "disabled" },
            );
            0
        }
        "list" => {
            style::header("SMART WORKSPACES PROFILES");
            for p in &core.config.workspaces.profiles {
                let active = if p.id == core.config.workspaces.active_profile { " (active)" } else { "" };
                style::kv(
                    &format!("{}{active}", p.id),
                    &format!("{} · perf={}", p.name, p.performance_profile),
                );
            }
            0
        }
        "switch" => {
            let Some(target) = profile_id else {
                style::err("Usage: velo workspace switch <general|development|gaming|productivity>");
                return 1;
            };
            let Some(profile) = core
                .config
                .workspaces
                .profiles
                .iter()
                .find(|p| p.id.eq_ignore_ascii_case(target))
                .cloned()
            else {
                style::err(&format!("Unknown workspace profile '{target}'."));
                return 1;
            };
            core.config.workspaces.active_profile = profile.id.clone();
            core.config.performance.profile = profile.performance_profile;
            let _ = core.config.save();
            let _ = apply_performance_profile(
                profile.performance_profile,
                core.config.performance.adaptive_animations,
            );
            let _ = core.events.publish(VeloceEventKind::WorkspaceProfileChanged {
                profile_id: profile.id.clone(),
            });
            style::ok(&format!(
                "Switched workspace to '{}' (performance profile: {})",
                profile.name, profile.performance_profile
            ));
            0
        }
        other => {
            style::err(&format!("Unknown workspace action '{other}' (expected: status, list, switch)"));
            1
        }
    }
}

fn cmd_bridge(core: &VeloceCore, action: &str, args: &[String]) -> i32 {
    match action {
        "search" => {
            let query = args.join(" ");
            let mut items = Vec::new();

            if let Some(val) = veloce_core::calc::evaluate_math(&query) {
                let formatted = if (val.fract()).abs() < 1e-9 {
                    format!("{}", val as i64)
                } else {
                    format!("{val:.4}")
                };
                items.push(serde_json::json!({
                    "kind": "calc",
                    "id": formatted,
                    "title": format!("= {formatted}"),
                    "subtitle": format!("Calculation: {query}"),
                    "exec": ""
                }));
            }

            let apps = core.discover_apps();
            for sc in search_apps(&query, &apps, &core.config.aliases, &core.config.recent_apps)
                .into_iter()
                .take(6)
            {
                items.push(serde_json::json!({
                    "kind": "app",
                    "id": sc.app.id,
                    "title": sc.app.name,
                    "subtitle": sc.app.comment.unwrap_or_else(|| sc.app.exec.clone()),
                    "exec": format!("velo launch {}", sc.app.id)
                }));
            }

            for c in core.registry.search(&query).into_iter().take(5) {
                items.push(serde_json::json!({
                    "kind": "command",
                    "id": c.name,
                    "title": format!("velo {}", c.name),
                    "subtitle": c.summary,
                    "exec": c.usage
                }));
            }

            for p in &core.config.workspaces.profiles {
                if query.is_empty()
                    || p.name.to_lowercase().contains(&query.to_lowercase())
                    || p.id.to_lowercase().contains(&query.to_lowercase())
                    || "workspace".contains(&query.to_lowercase())
                {
                    items.push(serde_json::json!({
                        "kind": "workspace",
                        "id": p.id,
                        "title": format!("Workspace: {}", p.name),
                        "subtitle": format!("Profile: {}", p.performance_profile),
                        "exec": format!("velo workspace switch {}", p.id)
                    }));
                }
            }

            println!("{}", serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string()));
            0
        }
        "state" => {
            let snap = core.system_snapshot();
            let payload = serde_json::json!({
                "identity": core.identity,
                "config": core.config,
                "telemetry": snap,
                "tokens": core.tokens,
            });
            println!("{}", serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string()));
            0
        }
        _ => {
            eprintln!("Usage: velo bridge <search <query>|state>");
            1
        }
    }
}

fn run_passthrough(program: &str, args: &[String]) -> i32 {
    match Command::new(program).args(args).status() {
        Ok(s) => s.code().unwrap_or(0),
        Err(e) => {
            style::err(&format!("Could not run '{program}': {e}"));
            1
        }
    }
}

fn confirm(prompt: &str) -> bool {
    print!("  {}?{} {} [y/N]: ", style::WARNING, style::RESET, prompt);
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).is_ok()
        && matches!(input.trim().to_lowercase().as_str(), "y" | "yes" | "o" | "oui")
}

fn summarize_command(cmd: &Commands) -> (String, Vec<String>) {
    match cmd {
        Commands::Launch { app, .. } => ("launch".into(), vec![app.clone()]),
        Commands::Open { path } => ("open".into(), vec![path.display().to_string()]),
        Commands::Run { command, args } => {
            let mut a = vec![command.clone()];
            a.extend(args.clone());
            ("run".into(), a)
        }
        Commands::Search { query } => ("search".into(), vec![query.clone()]),
        Commands::Where { app } => ("where".into(), vec![app.clone()]),
        Commands::Kill { app, .. } => ("kill".into(), vec![app.clone()]),
        Commands::History { .. } => ("history".into(), vec![]),
        Commands::Sys { .. } => ("sys".into(), vec![]),
        Commands::Perf { action, .. } => ("perf".into(), vec![action.clone()]),
        Commands::Monitor { .. } => ("monitor".into(), vec![]),
        Commands::Services { action, .. } => ("services".into(), vec![action.clone()]),
        Commands::Devices => ("devices".into(), vec![]),
        Commands::Net { action } => ("net".into(), vec![action.clone()]),
        Commands::Ports => ("ports".into(), vec![]),
        Commands::Update => ("update".into(), vec![]),
        Commands::Clean { .. } => ("clean".into(), vec![]),
        Commands::Pkg { action, .. } => ("pkg".into(), vec![action.clone()]),
        Commands::Snapshot { action, .. } => ("snapshot".into(), vec![action.clone()]),
        Commands::Theme { action, .. } => ("theme".into(), vec![action.clone()]),
        Commands::Desktop { action, .. } => ("desktop".into(), vec![action.clone()]),
        Commands::Alias { action, .. } => ("alias".into(), vec![action.clone()]),
        Commands::Ask { question, .. } => ("ask".into(), question.clone()),
        Commands::Workspace { action, .. } => ("workspace".into(), vec![action.clone()]),
        Commands::Bridge { .. } => ("completions".into(), vec![]),
        Commands::Completions { .. } => ("completions".into(), vec![]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_all_primary_subcommands() {
        assert!(Cli::try_parse_from(["velo", "launch", "firefox"]).is_ok());
        assert!(Cli::try_parse_from(["velo", "sys", "--json"]).is_ok());
        assert!(Cli::try_parse_from(["velo", "perf", "set", "gaming"]).is_ok());
        assert!(Cli::try_parse_from(["velo", "theme", "tokens"]).is_ok());
        assert!(Cli::try_parse_from(["velo", "ask", "what", "colors", "are", "used"]).is_ok());
        assert!(Cli::try_parse_from(["velo", "completions", "zsh"]).is_ok());
    }

    #[test]
    fn ask_answers_local_veloceos_questions_offline() {
        let core = VeloceCore::init().unwrap();
        let ans = ask::answer_locally(&core, "What are the VeloceOS palette colors?").unwrap();
        assert!(ans.contains("#1034A6"));
        assert!(ans.contains("#E62E2D"));
        assert!(ans.contains("#38B28E"));

        let shortcuts = ask::answer_locally(&core, "Show me keyboard shortcuts").unwrap();
        assert!(shortcuts.contains("Super+Space"));
        assert!(shortcuts.contains("Veloce Overlay"));

        assert!(ask::answer_locally(&core, "Write a poem about quantum physics").is_none());
    }
}
