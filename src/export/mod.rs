use anyhow::Result;
use csv::Writer;
use serde::Serialize;
use std::fs::File;
use std::path::Path;

use crate::aggregator::OverallStats;
use crate::types::{Connection, ProcessStats};

/// Export connections to JSON file
pub fn export_connections_json(connections: &[&Connection], path: &Path) -> Result<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, &connections)?;
    log::info!("Exported {} connections to {:?}", connections.len(), path);
    Ok(())
}

/// Export process stats to JSON file
pub fn export_process_stats_json(stats: &[ProcessStats], path: &Path) -> Result<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, &stats)?;
    log::info!("Exported {} process stats to {:?}", stats.len(), path);
    Ok(())
}

/// Export connections to CSV file
pub fn export_connections_csv(connections: &[&Connection], path: &Path) -> Result<()> {
    let file = File::create(path)?;
    let mut writer = Writer::from_writer(file);

    // Write header
    writer.write_record(&[
        "PID",
        "Process",
        "Protocol",
        "Src IP",
        "Src Port",
        "Dst IP",
        "Dst Port",
        "Bytes Sent",
        "Bytes Received",
        "Packets Sent",
        "Packets Received",
    ])?;

    // Write data
    for conn in connections {
        writer.write_record(&[
            conn.pid.map(|p| p.to_string()).unwrap_or_default(),
            conn.process_name.clone().unwrap_or_default(),
            conn.key.protocol.as_str().to_string(),
            conn.key.src_ip.to_string(),
            conn.key.src_port.to_string(),
            conn.key.dst_ip.to_string(),
            conn.key.dst_port.to_string(),
            conn.bytes_sent.to_string(),
            conn.bytes_received.to_string(),
            conn.packets_sent.to_string(),
            conn.packets_received.to_string(),
        ])?;
    }

    writer.flush()?;
    log::info!("Exported {} connections to {:?}", connections.len(), path);
    Ok(())
}

/// Export process stats to CSV file
pub fn export_process_stats_csv(stats: &[ProcessStats], path: &Path) -> Result<()> {
    let file = File::create(path)?;
    let mut writer = Writer::from_writer(file);

    // Write header
    writer.write_record(&[
        "PID",
        "Name",
        "Command",
        "Connections",
        "Bytes Sent",
        "Bytes Received",
        "Bandwidth Up (B/s)",
        "Bandwidth Down (B/s)",
    ])?;

    // Write data
    for stat in stats {
        writer.write_record(&[
            stat.pid.to_string(),
            stat.name.clone(),
            stat.command_line.clone(),
            stat.connections.len().to_string(),
            stat.total_bytes_sent.to_string(),
            stat.total_bytes_received.to_string(),
            format!("{:.2}", stat.bandwidth_up),
            format!("{:.2}", stat.bandwidth_down),
        ])?;
    }

    writer.flush()?;
    log::info!("Exported {} process stats to {:?}", stats.len(), path);
    Ok(())
}

/// Format bytes in human-readable form
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;

    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }

    format!("{:.2} {}", size, UNITS[unit_idx])
}

/// Format bandwidth in human-readable form
pub fn format_bandwidth(bytes_per_sec: f64) -> String {
    format!("{}/s", format_bytes(bytes_per_sec as u64))
}
