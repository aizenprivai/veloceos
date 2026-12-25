use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Represents a hardware metric that is either genuinely measured or explicitly unavailable.
/// VeloceOS Core NEVER fabricates or estimates missing hardware metrics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status", content = "value", rename_all = "lowercase")]
pub enum MetricValue<T> {
    Available(T),
    Unavailable(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemoryInfo {
    pub total_kib: u64,
    pub available_kib: u64,
    pub used_kib: u64,
    pub used_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThermalReading {
    pub zone: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatteryInfo {
    pub name: String,
    pub capacity_percent: u8,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SystemSnapshot {
    pub cpu_model: MetricValue<String>,
    pub cpu_cores: usize,
    pub memory: MetricValue<MemoryInfo>,
    pub uptime_seconds: MetricValue<u64>,
    pub thermals: MetricValue<Vec<ThermalReading>>,
    pub batteries: Vec<BatteryInfo>,
    pub drm_devices: Vec<String>,
}

impl SystemSnapshot {
    /// Collect real, live host telemetry from Linux sysfs/procfs.
    /// Unavailable sensors are explicitly reported as `MetricValue::Unavailable`.
    pub fn collect() -> Self {
        let cpu_cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let cpu_model = read_cpu_model("/proc/cpuinfo")
            .map(MetricValue::Available)
            .unwrap_or_else(|| {
                MetricValue::Unavailable("/proc/cpuinfo not readable on this platform".to_string())
            });

        let memory = fs::read_to_string("/proc/meminfo")
            .ok()
            .and_then(|s| parse_proc_meminfo(&s))
            .map(MetricValue::Available)
            .unwrap_or_else(|| {
                MetricValue::Unavailable("/proc/meminfo not readable on this platform".to_string())
            });

        let uptime_seconds = fs::read_to_string("/proc/uptime")
            .ok()
            .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
            .map(|v| MetricValue::Available(v as u64))
            .unwrap_or_else(|| {
                MetricValue::Unavailable("/proc/uptime not readable on this platform".to_string())
            });

        let thermals = read_thermals(Path::new("/sys/class/thermal"));
        let batteries = read_batteries(Path::new("/sys/class/power_supply"));
        let drm_devices = read_drm_devices(Path::new("/sys/class/drm"));

        Self {
            cpu_model,
            cpu_cores,
            memory,
            uptime_seconds,
            thermals,
            batteries,
            drm_devices,
        }
    }
}

pub fn parse_proc_meminfo(content: &str) -> Option<MemoryInfo> {
    let mut total = None;
    let mut available = None;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.split_whitespace().next()?.parse::<u64>().ok();
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            available = rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    let total_kib = total?;
    let available_kib = available?;
    let used_kib = total_kib.saturating_sub(available_kib);
    let used_percent = if total_kib > 0 {
        (used_kib as f32 / total_kib as f32) * 100.0
    } else {
        0.0
    };
    Some(MemoryInfo {
        total_kib,
        available_kib,
        used_kib,
        used_percent,
    })
}

fn read_cpu_model(path: &str) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?;
    for line in raw.lines() {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim() == "model name" {
                let model = v.trim();
                if !model.is_empty() {
                    return Some(model.to_string());
                }
            }
        }
    }
    None
}

fn read_thermals(base: &Path) -> MetricValue<Vec<ThermalReading>> {
    let Ok(entries) = fs::read_dir(base) else {
        return MetricValue::Unavailable("thermal sysfs unavailable".to_string());
    };
    let mut readings = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("thermal_zone") {
            continue;
        }
        let temp_path = entry.path().join("temp");
        let type_path = entry.path().join("type");
        if let Ok(raw_temp) = fs::read_to_string(&temp_path) {
            if let Ok(milli_c) = raw_temp.trim().parse::<f32>() {
                let zone = fs::read_to_string(&type_path)
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(name);
                readings.push(ThermalReading {
                    zone,
                    celsius: milli_c / 1000.0,
                });
            }
        }
    }
    if readings.is_empty() {
        MetricValue::Unavailable("no thermal sensors reported".to_string())
    } else {
        MetricValue::Available(readings)
    }
}

fn read_batteries(base: &Path) -> Vec<BatteryInfo> {
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.starts_with("BAT") {
            continue;
        }
        let cap = fs::read_to_string(entry.path().join("capacity"))
            .ok()
            .and_then(|s| s.trim().parse::<u8>().ok());
        let status = fs::read_to_string(entry.path().join("status"))
            .ok()
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        if let Some(capacity_percent) = cap {
            out.push(BatteryInfo {
                name,
                capacity_percent,
                status,
            });
        }
    }
    out
}

fn read_drm_devices(base: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut cards: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("card") && !n.contains('-'))
        .collect();
    cards.sort();
    cards
}
