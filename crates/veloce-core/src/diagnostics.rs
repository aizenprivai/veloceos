use crate::monitor::MetricValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Single slow startup unit identified by `systemd-analyze blame`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StartupUnit {
    pub unit: String,
    pub duration_ms: u64,
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StartupReport {
    pub summary: MetricValue<String>,
    pub slowest_units: MetricValue<Vec<StartupUnit>>,
}

/// Real GPU driver & utilization telemetry (never fabricated).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GpuDeviceReport {
    pub name: String,
    pub driver: String,
    pub utilization_percent: MetricValue<u8>,
    pub vram_used_mib: MetricValue<u64>,
    pub vram_total_mib: MetricValue<u64>,
    pub temperature_c: MetricValue<f32>,
}

/// Storage Analyzer entry for largest files/directories.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageEntry {
    pub path: PathBuf,
    pub bytes: u64,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StorageReport {
    pub root: PathBuf,
    pub total_bytes: u64,
    pub largest_items: Vec<StorageEntry>,
}

/// Parsed Flatpak sandbox permissions for an installed application.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlatpakPermissionSet {
    pub app_id: String,
    pub sections: BTreeMap<String, Vec<String>>,
}

/// Analyze boot performance using `systemd-analyze` & `systemd-analyze blame`.
pub fn analyze_startup(top_n: usize) -> StartupReport {
    let summary = Command::new("systemd-analyze")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .map(MetricValue::Available)
        .unwrap_or_else(|| {
            MetricValue::Unavailable("systemd-analyze unavailable on this host".to_string())
        });

    let slowest_units = Command::new("systemd-analyze")
        .args(["blame", "--no-pager"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| parse_systemd_blame(&String::from_utf8_lossy(&o.stdout), top_n))
        .map(MetricValue::Available)
        .unwrap_or_else(|| {
            MetricValue::Unavailable("systemd-analyze blame unavailable on this host".to_string())
        });

    StartupReport {
        summary,
        slowest_units,
    }
}

/// Parse `systemd-analyze blame` output into sorted `StartupUnit` entries with actionable hints.
pub fn parse_systemd_blame(output: &str, top_n: usize) -> Vec<StartupUnit> {
    let mut units = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(dur_str) = parts.next() else { continue };
        let Some(unit_str) = parts.next() else { continue };
        if let Some(ms) = parse_systemd_duration_ms(dur_str) {
            units.push(StartupUnit {
                hint: startup_hint(unit_str, ms),
                unit: unit_str.to_string(),
                duration_ms: ms,
            });
        }
    }
    units.sort_by(|a, b| b.duration_ms.cmp(&a.duration_ms));
    units.truncate(top_n);
    units
}

fn parse_systemd_duration_ms(s: &str) -> Option<u64> {
    if let Some(v) = s.strip_suffix("ms") {
        return v.parse::<f64>().ok().map(|n| n.round() as u64);
    }
    if let Some(v) = s.strip_suffix('s') {
        return v.parse::<f64>().ok().map(|n| (n * 1000.0).round() as u64);
    }
    None
}

fn startup_hint(unit: &str, duration_ms: u64) -> Option<String> {
    if unit.contains("NetworkManager-wait-online") {
        return Some("Can usually be disabled (`systemctl disable NetworkManager-wait-online.service`) to cut boot time.".to_string());
    }
    if unit.contains("docker.service") && duration_ms > 500 {
        return Some("Use socket activation (`docker.socket`) instead of starting `docker.service` at boot.".to_string());
    }
    if duration_ms >= 2000 {
        return Some("Slow startup unit (>=2s): inspect with `systemctl status` and `journalctl -u`.".to_string());
    }
    None
}

/// Collect honest GPU hardware & utilization metrics (NVIDIA via `nvidia-smi`, AMD/Intel via sysfs DRM).
pub fn inspect_gpus() -> Vec<GpuDeviceReport> {
    let mut gpus = Vec::new();

    // 1. NVIDIA via nvidia-smi
    if let Ok(out) = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,driver_version,utilization.gpu,memory.used,memory.total,temperature.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let cols: Vec<&str> = line.split(',').map(str::trim).collect();
                if cols.len() >= 6 {
                    gpus.push(GpuDeviceReport {
                        name: cols[0].to_string(),
                        driver: format!("nvidia {}", cols[1]),
                        utilization_percent: cols[2]
                            .parse::<u8>()
                            .map(MetricValue::Available)
                            .unwrap_or_else(|_| MetricValue::Unavailable("not reported".into())),
                        vram_used_mib: cols[3]
                            .parse::<u64>()
                            .map(MetricValue::Available)
                            .unwrap_or_else(|_| MetricValue::Unavailable("not reported".into())),
                        vram_total_mib: cols[4]
                            .parse::<u64>()
                            .map(MetricValue::Available)
                            .unwrap_or_else(|_| MetricValue::Unavailable("not reported".into())),
                        temperature_c: cols[5]
                            .parse::<f32>()
                            .map(MetricValue::Available)
                            .unwrap_or_else(|_| MetricValue::Unavailable("not reported".into())),
                    });
                }
            }
        }
    }

    if !gpus.is_empty() {
        return gpus;
    }

    // 2. Linux DRM sysfs (AMD / Intel / VirtIO)
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with("card") || name.contains('-') {
                continue;
            }
            let dev = entry.path().join("device");
            let driver = fs::read_link(dev.join("driver"))
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                .unwrap_or_else(|| "drm".to_string());

            let util = fs::read_to_string(dev.join("gpu_busy_percent"))
                .ok()
                .and_then(|s| s.trim().parse::<u8>().ok())
                .map(MetricValue::Available)
                .unwrap_or_else(|| MetricValue::Unavailable("driver does not expose gpu_busy_percent".into()));

            let vram_used = fs::read_to_string(dev.join("mem_info_vram_used"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|b| MetricValue::Available(b / (1024 * 1024)))
                .unwrap_or_else(|| MetricValue::Unavailable("VRAM usage not exposed by driver".into()));

            let vram_total = fs::read_to_string(dev.join("mem_info_vram_total"))
                .ok()
                .and_then(|s| s.trim().parse::<u64>().ok())
                .map(|b| MetricValue::Available(b / (1024 * 1024)))
                .unwrap_or_else(|| MetricValue::Unavailable("VRAM total not exposed by driver".into()));

            gpus.push(GpuDeviceReport {
                name: format!("DRM {name}"),
                driver,
                utilization_percent: util,
                vram_used_mib: vram_used,
                vram_total_mib: vram_total,
                temperature_c: MetricValue::Unavailable("read via hwmon sensor if present".into()),
            });
        }
    }

    gpus
}

/// Real Storage Analyzer: computes exact sizes of immediate children under `root`
/// (recursing into subdirectories safely without following symlinks) and returns the top N.
pub fn analyze_storage(root: &Path, top_n: usize) -> StorageReport {
    let mut items = Vec::new();
    let mut total_bytes = 0u64;

    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else { continue };
            if meta.file_type().is_symlink() {
                continue;
            }
            let is_dir = meta.is_dir();
            let bytes = if is_dir {
                dir_size_recursive(&path, 0)
            } else {
                meta.len()
            };
            total_bytes = total_bytes.saturating_add(bytes);
            items.push(StorageEntry { path, bytes, is_dir });
        }
    }

    items.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    items.truncate(top_n);

    StorageReport {
        root: root.to_path_buf(),
        total_bytes,
        largest_items: items,
    }
}

fn dir_size_recursive(path: &Path, depth: usize) -> u64 {
    if depth > 12 {
        return 0;
    }
    let mut sum = 0u64;
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(meta) = fs::symlink_metadata(&p) else { continue };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            sum = sum.saturating_add(dir_size_recursive(&p, depth + 1));
        } else {
            sum = sum.saturating_add(meta.len());
        }
    }
    sum
}

/// Parse `flatpak info --show-permissions <app_id>` output into structured sandbox sections.
pub fn parse_flatpak_permissions(app_id: &str, raw: &str) -> FlatpakPermissionSet {
    let mut sections: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current = "General".to_string();

    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            current = t[1..t.len() - 1].to_string();
            continue;
        }
        sections.entry(current.clone()).or_default().push(t.to_string());
    }

    FlatpakPermissionSet {
        app_id: app_id.to_string(),
        sections,
    }
}

/// Inspect installed Flatpak apps and their sandbox permissions (if `flatpak` is installed).
pub fn inspect_flatpak_permissions(filter_app: Option<&str>) -> MetricValue<Vec<FlatpakPermissionSet>> {
    let Ok(list_out) = Command::new("flatpak")
        .args(["list", "--app", "--columns=application"])
        .output()
    else {
        return MetricValue::Unavailable("flatpak is not installed on this host".to_string());
    };
    if !list_out.status.success() {
        return MetricValue::Unavailable("flatpak list failed".to_string());
    }

    let mut sets = Vec::new();
    for app_id in String::from_utf8_lossy(&list_out.stdout)
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some(f) = filter_app {
            if !app_id.to_lowercase().contains(&f.to_lowercase()) {
                continue;
            }
        }
        if let Ok(perm_out) = Command::new("flatpak")
            .args(["info", "--show-permissions", app_id])
            .output()
        {
            if perm_out.status.success() {
                sets.push(parse_flatpak_permissions(
                    app_id,
                    &String::from_utf8_lossy(&perm_out.stdout),
                ));
            }
        }
    }
    MetricValue::Available(sets)
}
