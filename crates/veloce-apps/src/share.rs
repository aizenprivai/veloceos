use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use veloce_core::error::{Result, VeloceError};

/// Veloce Share — Zero-dependency local LAN HTTP file sharing server.
/// Serves a single file safely with `Content-Disposition: attachment` and exact Content-Length.
pub fn serve_file_once_or_loop(file_path: &Path, port: u16, max_downloads: Option<usize>) -> Result<()> {
    if !file_path.is_file() {
        return Err(VeloceError::Config(format!(
            "file not found: {}",
            file_path.display()
        )));
    }
    let filename = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("shared-file")
        .to_string();
    let payload = fs::read(file_path).map_err(|source| VeloceError::Io {
        path: file_path.display().to_string(),
        source,
    })?;

    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).map_err(|source| VeloceError::Io {
        path: addr.clone(),
        source,
    })?;

    println!("Veloce Share active: http://0.0.0.0:{port}/{filename} ({} bytes)", payload.len());
    println!("Press Ctrl+C to stop sharing.");

    let mut served = 0usize;
    for stream in listener.incoming() {
        let Ok(mut conn) = stream else { continue };
        let mut req_buf = [0u8; 1024];
        let _ = conn.read(&mut req_buf);

        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{filename}\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            payload.len()
        );
        let _ = conn.write_all(header.as_bytes());
        let _ = conn.write_all(&payload);
        let _ = conn.flush();

        served += 1;
        if let Some(limit) = max_downloads {
            if served >= limit {
                break;
            }
        }
    }
    Ok(())
}
