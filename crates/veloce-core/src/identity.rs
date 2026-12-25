use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

/// Authoritative OS & desktop session identification.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct OsIdentity {
    pub name: String,
    pub pretty_name: String,
    pub id: String,
    pub build_id: String,
    pub desktop: String,
    pub session_type: String,
    pub hostname: String,
    pub kernel: String,
}

impl OsIdentity {
    /// Detect current OS identity from `/usr/lib/os-release` or `/etc/os-release`
    /// and standard environment variables. Never fabricates missing host fields.
    pub fn detect() -> Self {
        let os_rel = read_os_release("/usr/lib/os-release")
            .or_else(|| read_os_release("/etc/os-release"))
            .unwrap_or_default();

        let hostname = fs::read_to_string("/etc/hostname")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| std::env::var("HOSTNAME").ok())
            .or_else(|| std::env::var("COMPUTERNAME").ok())
            .unwrap_or_else(|| "unknown".to_string());

        let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| std::env::consts::OS.to_string());

        Self {
            name: os_rel
                .get("NAME")
                .cloned()
                .unwrap_or_else(|| "VeloceOS".to_string()),
            pretty_name: os_rel
                .get("PRETTY_NAME")
                .cloned()
                .unwrap_or_else(|| "VeloceOS 6.0 — AETHER KDE".to_string()),
            id: os_rel
                .get("ID")
                .cloned()
                .unwrap_or_else(|| "veloceos".to_string()),
            build_id: os_rel
                .get("BUILD_ID")
                .cloned()
                .unwrap_or_else(|| "6.0-aether-kde".to_string()),
            desktop: std::env::var("XDG_CURRENT_DESKTOP")
                .unwrap_or_else(|_| "unknown".to_string()),
            session_type: std::env::var("XDG_SESSION_TYPE")
                .unwrap_or_else(|_| "unknown".to_string()),
            hostname,
            kernel,
        }
    }
}

pub fn parse_os_release(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
            map.insert(k.trim().to_string(), val);
        }
    }
    map
}

fn read_os_release(path: &str) -> Option<HashMap<String, String>> {
    let raw = fs::read_to_string(path).ok()?;
    Some(parse_os_release(&raw))
}
