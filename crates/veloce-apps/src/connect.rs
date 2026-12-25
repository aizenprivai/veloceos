use std::process::Command;
use veloce_core::error::{Result, VeloceError};

/// Veloce Connect — Clean bridge to KDE Connect (`kdeconnect-cli`) without duplicating it.
pub fn list_devices() -> Result<String> {
    let out = Command::new("kdeconnect-cli")
        .arg("--list-devices")
        .output()
        .map_err(|e| VeloceError::SystemCommand {
            command: "kdeconnect-cli".into(),
            reason: e.to_string(),
        })?;
    if !out.status.success() {
        return Err(VeloceError::SystemCommand {
            command: "kdeconnect-cli --list-devices".into(),
            reason: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn ping_device(device_id: &str) -> Result<()> {
    let status = Command::new("kdeconnect-cli")
        .args(["-d", device_id, "--ping"])
        .status()
        .map_err(|e| VeloceError::SystemCommand {
            command: "kdeconnect-cli".into(),
            reason: e.to_string(),
        })?;
    if !status.success() {
        return Err(VeloceError::SystemCommand {
            command: format!("kdeconnect-cli -d {device_id} --ping"),
            reason: format!("exited with {status}"),
        });
    }
    Ok(())
}
