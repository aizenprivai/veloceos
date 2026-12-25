use crate::error::{Result, VeloceError};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Represents a dynamically discovered Linux `.desktop` application entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppEntry {
    /// Desktop ID without `.desktop` suffix (e.g. `firefox`, `org.kde.dolphin`).
    pub id: String,
    pub name: String,
    pub generic_name: Option<String>,
    pub comment: Option<String>,
    /// Cleaned `Exec` command with freedesktop field codes (`%u`, `%F`, etc.) removed.
    pub exec: String,
    pub icon: Option<String>,
    pub categories: Vec<String>,
    pub keywords: Vec<String>,
    pub terminal: bool,
    pub desktop_file: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScoredApp {
    pub app: AppEntry,
    pub score: i32,
    pub match_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatchResult {
    Exact(AppEntry),
    Ambiguous(Vec<ScoredApp>),
    NotFound { suggestions: Vec<ScoredApp> },
}

/// Standard XDG directories where Linux `.desktop` entries live (user overrides system).
pub fn default_desktop_dirs() -> Vec<PathBuf> {
    let mut dirs_list = Vec::new();
    if let Some(data_local) = dirs::data_local_dir() {
        dirs_list.push(data_local.join("applications"));
        dirs_list.push(data_local.join("flatpak/exports/share/applications"));
    }
    dirs_list.push(PathBuf::from("/usr/local/share/applications"));
    dirs_list.push(PathBuf::from("/usr/share/applications"));
    dirs_list.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));
    dirs_list
}

/// Dynamically discover all visible applications from the provided `.desktop` directories.
/// Earlier directories take precedence over later ones (matching XDG basedir spec).
pub fn discover_apps_in(search_dirs: &[PathBuf]) -> Vec<AppEntry> {
    let mut by_id: HashMap<String, AppEntry> = HashMap::new();
    for dir in search_dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            if let Some(app) = parse_desktop_file(&path) {
                by_id.entry(app.id.clone()).or_insert(app);
            }
        }
    }
    let mut apps: Vec<AppEntry> = by_id.into_values().collect();
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

/// Discover installed applications using standard XDG application directories.
pub fn discover_apps() -> Vec<AppEntry> {
    discover_apps_in(&default_desktop_dirs())
}

/// Parse a single freedesktop `.desktop` file into an `AppEntry`.
/// Returns `None` for non-Application, Hidden, or NoDisplay entries.
pub fn parse_desktop_file(path: &Path) -> Option<AppEntry> {
    let raw = fs::read_to_string(path).ok()?;
    let mut in_entry = false;
    let mut map: HashMap<String, String> = HashMap::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            in_entry = trimmed == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            // Prefer non-localized base keys
            let key = k.trim();
            if !key.contains('[') {
                map.insert(key.to_string(), v.trim().to_string());
            }
        }
    }

    if map.get("Type").map(String::as_str) != Some("Application") {
        return None;
    }
    if map.get("NoDisplay").map(String::as_str) == Some("true")
        || map.get("Hidden").map(String::as_str) == Some("true")
    {
        return None;
    }

    let name = map.get("Name")?.trim().to_string();
    let exec_raw = map.get("Exec")?.trim();
    let exec = strip_desktop_field_codes(exec_raw);
    if name.is_empty() || exec.is_empty() {
        return None;
    }

    let id = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&name)
        .to_string();

    let split_semi = |key: &str| -> Vec<String> {
        map.get(key)
            .map(|v| {
                v.split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    };

    Some(AppEntry {
        id,
        name,
        generic_name: map.get("GenericName").cloned().filter(|s| !s.is_empty()),
        comment: map.get("Comment").cloned().filter(|s| !s.is_empty()),
        exec,
        icon: map.get("Icon").cloned().filter(|s| !s.is_empty()),
        categories: split_semi("Categories"),
        keywords: split_semi("Keywords"),
        terminal: map.get("Terminal").map(String::as_str) == Some("true"),
        desktop_file: path.to_path_buf(),
    })
}

/// Remove freedesktop Exec field codes (`%u`, `%U`, `%f`, `%F`, `%i`, `%c`, `%k`, etc.).
pub fn strip_desktop_field_codes(exec: &str) -> String {
    let mut out = Vec::new();
    for token in exec.split_whitespace() {
        if token.len() == 2 && token.starts_with('%') {
            continue;
        }
        out.push(token);
    }
    out.join(" ")
}

/// Fuzzy subsequence score (higher is better; `None` if not a subsequence).
pub fn fuzzy_subsequence_score(query: &str, target: &str) -> Option<i32> {
    let q_chars: Vec<char> = query.to_lowercase().chars().collect();
    let t_chars: Vec<char> = target.to_lowercase().chars().collect();
    if q_chars.is_empty() {
        return Some(0);
    }
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut consecutive = 0i32;
    for (ti, &tc) in t_chars.iter().enumerate() {
        if qi < q_chars.len() && tc == q_chars[qi] {
            qi += 1;
            consecutive += 1;
            score += 10 + consecutive * 6;
            if ti == 0 || matches!(t_chars[ti - 1], ' ' | '-' | '_' | '.') {
                score += 12;
            }
        } else {
            consecutive = 0;
        }
    }
    if qi == q_chars.len() {
        Some(score - (t_chars.len() as i32 - q_chars.len() as i32).max(0))
    } else {
        None
    }
}

/// Search discovered applications with alias resolution, category/generic matching,
/// fuzzy matching, and recent-usage boost.
pub fn search_apps(
    query: &str,
    apps: &[AppEntry],
    aliases: &BTreeMap<String, String>,
    recent_apps: &[String],
) -> Vec<ScoredApp> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return apps
            .iter()
            .take(15)
            .map(|a| ScoredApp {
                app: a.clone(),
                score: recent_boost(&a.id, recent_apps),
                match_reason: "recent".to_string(),
            })
            .collect();
    }

    let resolved_alias = aliases.get(&q).map(|s| s.to_lowercase());
    let mut results = Vec::new();

    for app in apps {
        let id_l = app.id.to_lowercase();
        let short_id = id_l.rsplit('.').next().unwrap_or(&id_l);
        let name_l = app.name.to_lowercase();
        let exec_bin = app
            .exec
            .split_whitespace()
            .next()
            .unwrap_or("")
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_lowercase();

        let mut best: Option<(i32, &str)> = None;
        let mut consider = |score: i32, reason: &'static str| {
            if best.map_or(true, |(s, _)| score > s) {
                best = Some((score, reason));
            }
        };

        if let Some(ref target) = resolved_alias {
            if id_l == *target || short_id == *target || name_l == *target || exec_bin == *target {
                consider(1200, "alias");
            }
        }
        if id_l == q || short_id == q || name_l == q || exec_bin == q {
            consider(1000, "exact");
        } else if name_l.starts_with(&q) || short_id.starts_with(&q) || exec_bin.starts_with(&q) {
            consider(750, "prefix");
        } else if name_l.contains(&q) || id_l.contains(&q) {
            consider(550, "substring");
        }

        if let Some(ref gn) = app.generic_name {
            let gn_l = gn.to_lowercase();
            if gn_l == q {
                consider(700, "generic");
            } else if gn_l.contains(&q) {
                consider(480, "generic");
            }
        }
        if app.categories.iter().any(|c| c.to_lowercase() == q) {
            consider(450, "category");
        }
        if app.keywords.iter().any(|k| k.to_lowercase().contains(&q)) {
            consider(420, "keyword");
        }
        if let Some(ref c) = app.comment {
            if c.to_lowercase().contains(&q) {
                consider(320, "comment");
            }
        }
        if let Some(fz) = fuzzy_subsequence_score(&q, &app.name) {
            if fz > 15 {
                consider(200 + fz, "fuzzy");
            }
        }

        if let Some((score, reason)) = best {
            results.push(ScoredApp {
                app: app.clone(),
                score: score + recent_boost(&app.id, recent_apps),
                match_reason: reason.to_string(),
            });
        }
    }

    results.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.app.name.cmp(&b.app.name)));
    results
}

/// Resolve an application query into Exact, Ambiguous, or NotFound with suggestions.
pub fn resolve_app(
    query: &str,
    apps: &[AppEntry],
    aliases: &BTreeMap<String, String>,
    recent_apps: &[String],
) -> MatchResult {
    let scored = search_apps(query, apps, aliases, recent_apps);
    if scored.is_empty() {
        return MatchResult::NotFound {
            suggestions: Vec::new(),
        };
    }

    let top = &scored[0];
    if top.score >= 950 {
        return MatchResult::Exact(top.app.clone());
    }
    if scored.len() == 1 && top.score >= 400 {
        return MatchResult::Exact(top.app.clone());
    }
    if scored.len() > 1 && top.score >= 700 && (top.score - scored[1].score) >= 200 {
        return MatchResult::Exact(top.app.clone());
    }
    if top.score >= 300 {
        return MatchResult::Ambiguous(scored.into_iter().take(6).collect());
    }
    MatchResult::NotFound {
        suggestions: scored.into_iter().take(5).collect(),
    }
}

/// Launch a discovered application asynchronously and verify process spawn succeeded.
/// Never silently pretends a launch succeeded if the binary cannot be spawned.
pub fn launch_app(app: &AppEntry, extra_args: &[String]) -> Result<u32> {
    let parts = split_exec_tokens(&app.exec);
    let Some((program, base_args)) = parts.split_first() else {
        return Err(VeloceError::LaunchFailed {
            target: app.name.clone(),
            reason: "empty Exec command".to_string(),
        });
    };

    let mut cmd = if app.terminal {
        let mut c = Command::new("konsole");
        c.arg("-e").arg(program).args(base_args).args(extra_args);
        c
    } else {
        let mut c = Command::new(program);
        c.args(base_args).args(extra_args);
        c
    };

    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| VeloceError::LaunchFailed {
            target: app.name.clone(),
            reason: e.to_string(),
        })?;

    Ok(child.id())
}

fn recent_boost(app_id: &str, recent_apps: &[String]) -> i32 {
    recent_apps
        .iter()
        .position(|id| id == app_id)
        .map(|idx| (32 - idx as i32).max(0) * 3)
        .unwrap_or(0)
}

fn split_exec_tokens(exec: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_quote: Option<char> = None;
    for ch in exec.chars() {
        match in_quote {
            Some(q) if ch == q => in_quote = None,
            Some(_) => cur.push(ch),
            None if ch == '"' || ch == '\'' => in_quote = Some(ch),
            None if ch.is_whitespace() => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
            }
            None => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}
