use crate::apps::fuzzy_subsequence_score;
use crate::error::{Result, VeloceError};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CommandCategory {
    Application,
    System,
    Desktop,
    Ai,
    User,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CommandSpec {
    pub name: String,
    pub summary: String,
    pub usage: String,
    pub category: CommandCategory,
    pub destructive: bool,
    pub aliases: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoryEntry {
    pub timestamp: DateTime<Utc>,
    pub command: String,
    pub args: Vec<String>,
    pub success: bool,
}

/// Single authoritative Command Registry shared across `velo` CLI,
/// Veloce Command Palette, Veloce Center, and Veloce Overlay.
#[derive(Debug, Clone)]
pub struct CommandRegistry {
    commands: Vec<CommandSpec>,
}

impl CommandRegistry {
    /// Build the canonical VeloceOS command registry (all Milestone 4 + Additional Req commands).
    pub fn with_builtins() -> Self {
        let builtins = vec![
            // Application Management
            spec("launch", "Find and launch installed applications intelligently", "velo launch <app>", CommandCategory::Application, false, &["l", "start"]),
            spec("open", "Open a file or directory with the default handler", "velo open <path>", CommandCategory::Application, false, &["o"]),
            spec("run", "Execute a supported system or user command", "velo run <command> [args...]", CommandCategory::Application, false, &["r"]),
            spec("search", "Search applications, commands, and files", "velo search <query>", CommandCategory::Application, false, &["s", "find"]),
            spec("where", "Locate an installed application or executable", "velo where <app>", CommandCategory::Application, false, &["which"]),
            spec("kill", "Terminate application processes safely", "velo kill <app>", CommandCategory::Application, true, &["stop"]),
            spec("history", "View recent Veloce command history", "velo history [--limit N]", CommandCategory::Application, false, &["hist"]),
            // System Management
            spec("sys", "Display OS identity and hardware summary", "velo sys [--json]", CommandCategory::System, false, &["info", "hw"]),
            spec("perf", "Inspect or switch performance profiles", "velo perf [status|set <profile>]", CommandCategory::System, false, &["game", "profile"]),
            spec("monitor", "Live CPU, RAM, GPU, thermal and process telemetry", "velo monitor [--once]", CommandCategory::System, false, &["top", "mon"]),
            spec("services", "Inspect and manage systemd services", "velo services [list|status|start|stop|restart <unit>]", CommandCategory::System, false, &["svc"]),
            spec("devices", "Inspect connected PCI, USB, audio and storage hardware", "velo devices", CommandCategory::System, false, &["dev"]),
            spec("net", "Inspect and manage network interfaces and connectivity", "velo net [status|wifi]", CommandCategory::System, false, &["network"]),
            spec("ports", "Inspect active network listeners and open ports", "velo ports", CommandCategory::System, false, &[]),
            spec("update", "Run safe Arch + Snapper + Flatpak system update", "velo update", CommandCategory::System, false, &["upgrade"]),
            spec("clean", "Run safe cache, orphan and journal cleanup", "velo clean [--yes]", CommandCategory::System, true, &["gc"]),
            spec("pkg", "Manage Arch / AUR / Flatpak packages", "velo pkg <search|install|remove|list|orphans> [args]", CommandCategory::System, false, &["pacman"]),
            spec("snapshot", "Manage Btrfs Snapper system snapshots", "velo snapshot [list|create|diff|rollback]", CommandCategory::System, false, &["snap"]),
            // Desktop Management
            spec("theme", "Inspect or apply VeloceOS AETHER theme & design tokens", "velo theme [status|tokens|apply]", CommandCategory::Desktop, false, &[]),
            spec("desktop", "Inspect or adjust KDE Plasma 6 desktop settings", "velo desktop [status|blur|animations|nightlight|keymap]", CommandCategory::Desktop, false, &["desk"]),
            // AI / Query
            spec("ask", "Answer questions about VeloceOS (local knowledge or external AI)", "velo ask <question>", CommandCategory::Ai, false, &["?"]),
        ];
        Self { commands: builtins }
    }

    pub fn all(&self) -> &[CommandSpec] {
        &self.commands
    }

    pub fn register(&mut self, spec: CommandSpec) {
        self.commands.retain(|c| c.name != spec.name);
        self.commands.push(spec);
    }

    /// Resolve a command by exact name or alias.
    pub fn resolve(&self, name: &str) -> Option<&CommandSpec> {
        let q = name.trim().to_lowercase();
        self.commands
            .iter()
            .find(|c| c.name == q || c.aliases.iter().any(|a| a == &q))
    }

    /// Fuzzy-search commands across name, aliases, and summary (powers CLI suggestions & Command Palette).
    pub fn search(&self, query: &str) -> Vec<&CommandSpec> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.commands.iter().collect();
        }
        let mut scored: Vec<(i32, &CommandSpec)> = self
            .commands
            .iter()
            .filter_map(|cmd| {
                if cmd.name == q || cmd.aliases.iter().any(|a| a == &q) {
                    return Some((1000, cmd));
                }
                if cmd.name.starts_with(&q) {
                    return Some((750, cmd));
                }
                if cmd.name.contains(&q) || cmd.summary.to_lowercase().contains(&q) {
                    return Some((500, cmd));
                }
                fuzzy_subsequence_score(&q, &cmd.name).map(|s| (200 + s, cmd))
            })
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
        scored.into_iter().map(|(_, c)| c).collect()
    }
}

/// Persistent command execution history (`~/.local/share/veloce/history.json`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommandHistory {
    pub entries: Vec<HistoryEntry>,
}

impl CommandHistory {
    pub fn default_path() -> PathBuf {
        crate::config::VeloceConfig::data_dir().join("history.json")
    }

    pub fn load_from(path: impl AsRef<Path>) -> Result<Self> {
        let p = path.as_ref();
        if !p.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(p).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })?;
        serde_json::from_str(&raw).map_err(|e| VeloceError::Serialization(e.to_string()))
    }

    pub fn record(&mut self, command: impl Into<String>, args: Vec<String>, success: bool) {
        self.entries.push(HistoryEntry {
            timestamp: Utc::now(),
            command: command.into(),
            args,
            success,
        });
        if self.entries.len() > 250 {
            let excess = self.entries.len() - 250;
            self.entries.drain(0..excess);
        }
    }

    pub fn save_to(&self, path: impl AsRef<Path>) -> Result<()> {
        let p = path.as_ref();
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).map_err(|source| VeloceError::Io {
                path: parent.display().to_string(),
                source,
            })?;
        }
        let content =
            serde_json::to_string_pretty(self).map_err(|e| VeloceError::Serialization(e.to_string()))?;
        fs::write(p, content).map_err(|source| VeloceError::Io {
            path: p.display().to_string(),
            source,
        })
    }
}

fn spec(
    name: &str,
    summary: &str,
    usage: &str,
    category: CommandCategory,
    destructive: bool,
    aliases: &[&str],
) -> CommandSpec {
    CommandSpec {
        name: name.to_string(),
        summary: summary.to_string(),
        usage: usage.to_string(),
        category,
        destructive,
        aliases: aliases.iter().map(|s| (*s).to_string()).collect(),
    }
}
