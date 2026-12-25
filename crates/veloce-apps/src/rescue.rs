use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CheckStatus {
    Ok,
    Warning,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RescueCheck {
    pub name: String,
    pub status: CheckStatus,
    pub detail: String,
    pub remedy: Option<String>,
}

/// Veloce Rescue — Real system health & recovery checks (zero fabricated results).
pub fn run_rescue_checks() -> Vec<RescueCheck> {
    let mut checks = Vec::new();

    // 1. Pacman lockfile check
    let pacman_lock = Path::new("/var/lib/pacman/db.lck");
    if pacman_lock.exists() {
        checks.push(RescueCheck {
            name: "Pacman Lock".into(),
            status: CheckStatus::Warning,
            detail: "/var/lib/pacman/db.lck is present".into(),
            remedy: Some("If no pacman process is running, remove with: sudo rm /var/lib/pacman/db.lck".into()),
        });
    } else {
        checks.push(RescueCheck {
            name: "Pacman Lock".into(),
            status: CheckStatus::Ok,
            detail: "No stale pacman lock detected".into(),
            remedy: None,
        });
    }

    // 2. DNS /etc/resolv.conf broken symlink check
    let resolv = Path::new("/etc/resolv.conf");
    if resolv.is_symlink() && !resolv.exists() {
        checks.push(RescueCheck {
            name: "DNS Configuration".into(),
            status: CheckStatus::Critical,
            detail: "/etc/resolv.conf is a broken symlink".into(),
            remedy: Some("Restart NetworkManager: sudo systemctl restart NetworkManager".into()),
        });
    } else if resolv.exists() {
        checks.push(RescueCheck {
            name: "DNS Configuration".into(),
            status: CheckStatus::Ok,
            detail: "/etc/resolv.conf exists and is readable".into(),
            remedy: None,
        });
    }

    // 3. Failed systemd services
    if let Ok(out) = Command::new("systemctl")
        .args(["--failed", "--no-legend", "--plain"])
        .output()
    {
        let failed: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(String::from)
            .collect();
        if failed.is_empty() {
            checks.push(RescueCheck {
                name: "Systemd Units".into(),
                status: CheckStatus::Ok,
                detail: "0 failed systemd units".into(),
                remedy: None,
            });
        } else {
            checks.push(RescueCheck {
                name: "Systemd Units".into(),
                status: CheckStatus::Critical,
                detail: format!("{} failed unit(s): {}", failed.len(), failed.join(", ")),
                remedy: Some("Inspect logs with: journalctl -p 3 -xb".into()),
            });
        }
    }

    checks
}
