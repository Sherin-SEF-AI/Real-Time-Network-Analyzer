use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::Path;

use crate::aggregator::{ConnectionStats, NetworkState, ProcessStats};

#[derive(Serialize, Deserialize)]
struct ExportData {
    timestamp: String,
    total_bandwidth_sent: u64,
    total_bandwidth_received: u64,
    total_packets: u64,
    connection_count: usize,
    uptime_seconds: u64,
    processes: Vec<ProcessExport>,
    connections: Vec<ConnectionExport>,
}

#[derive(Serialize, Deserialize)]
struct ProcessExport {
    pid: i32,
    name: String,
    cmdline: String,
    total_bytes_sent: u64,
    total_bytes_received: u64,
    connection_count: usize,
}

#[derive(Serialize, Deserialize)]
struct ConnectionExport {
    src_addr: String,
    dst_addr: String,
    src_port: Option<u16>,
    dst_port: Option<u16>,
    protocol: String,
    bytes_sent: u64,
    bytes_received: u64,
    packets_sent: u64,
    packets_received: u64,
    process_name: Option<String>,
    process_pid: Option<i32>,
}

impl From<&ProcessStats> for ProcessExport {
    fn from(stats: &ProcessStats) -> Self {
        Self {
            pid: stats.process.pid,
            name: stats.process.name.clone(),
            cmdline: stats.process.cmdline.clone(),
            total_bytes_sent: stats.total_bytes_sent,
            total_bytes_received: stats.total_bytes_received,
            connection_count: stats.connections.len(),
        }
    }
}

impl From<&ConnectionStats> for ConnectionExport {
    fn from(stats: &ConnectionStats) -> Self {
        Self {
            src_addr: stats.src_addr.to_string(),
            dst_addr: stats.dst_addr.to_string(),
            src_port: stats.src_port,
            dst_port: stats.dst_port,
            protocol: stats.protocol.as_str().to_string(),
            bytes_sent: stats.bytes_sent,
            bytes_received: stats.bytes_received,
            packets_sent: stats.packets_sent,
            packets_received: stats.packets_received,
            process_name: stats.process.as_ref().map(|p| p.name.clone()),
            process_pid: stats.process.as_ref().map(|p| p.pid),
        }
    }
}

pub fn export_snapshot(state: &NetworkState, output_path: &str) -> Result<()> {
    let (sent_bps, recv_bps) = state.get_total_bandwidth();

    let export_data = ExportData {
        timestamp: chrono::Utc::now().to_rfc3339(),
        total_bandwidth_sent: sent_bps,
        total_bandwidth_received: recv_bps,
        total_packets: state.get_total_packets(),
        connection_count: state.get_connection_count(),
        uptime_seconds: state.get_uptime().as_secs(),
        processes: state.get_processes().iter().map(ProcessExport::from).collect(),
        connections: state.get_connections().iter().map(ConnectionExport::from).collect(),
    };

    let path = Path::new(output_path);
    let extension = path.extension().and_then(|s| s.to_str());

    match extension {
        Some("json") => export_json(&export_data, output_path),
        Some("csv") => export_csv(&export_data, output_path),
        _ => export_json(&export_data, output_path), // Default to JSON
    }
}

fn export_json(data: &ExportData, output_path: &str) -> Result<()> {
    let file = File::create(output_path)
        .with_context(|| format!("Failed to create file: {}", output_path))?;

    serde_json::to_writer_pretty(file, data)
        .with_context(|| "Failed to write JSON")?;

    Ok(())
}

fn export_csv(data: &ExportData, output_path: &str) -> Result<()> {
    let file = File::create(output_path)
        .with_context(|| format!("Failed to create file: {}", output_path))?;

    let mut wtr = csv::Writer::from_writer(file);

    // Write connections to CSV
    wtr.write_record(&[
        "timestamp",
        "src_addr",
        "dst_addr",
        "src_port",
        "dst_port",
        "protocol",
        "bytes_sent",
        "bytes_received",
        "packets_sent",
        "packets_received",
        "process_name",
        "process_pid",
    ])?;

    for conn in &data.connections {
        wtr.write_record(&[
            &data.timestamp,
            &conn.src_addr,
            &conn.dst_addr,
            &conn.src_port.map(|p| p.to_string()).unwrap_or_default(),
            &conn.dst_port.map(|p| p.to_string()).unwrap_or_default(),
            &conn.protocol,
            &conn.bytes_sent.to_string(),
            &conn.bytes_received.to_string(),
            &conn.packets_sent.to_string(),
            &conn.packets_received.to_string(),
            &conn.process_name.clone().unwrap_or_default(),
            &conn.process_pid.map(|p| p.to_string()).unwrap_or_default(),
        ])?;
    }

    wtr.flush()?;
    Ok(())
}

pub fn export_process_summary(state: &NetworkState, output_path: &str) -> Result<()> {
    let file = File::create(output_path)?;
    let mut wtr = csv::Writer::from_writer(file);

    wtr.write_record(&[
        "pid",
        "name",
        "cmdline",
        "bytes_sent",
        "bytes_received",
        "total_bytes",
        "connections",
    ])?;

    for proc in state.get_processes() {
        wtr.write_record(&[
            &proc.process.pid.to_string(),
            &proc.process.name,
            &proc.process.cmdline,
            &proc.total_bytes_sent.to_string(),
            &proc.total_bytes_received.to_string(),
            &proc.total_bytes().to_string(),
            &proc.connections.len().to_string(),
        ])?;
    }

    wtr.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_data_serialization() {
        let data = ExportData {
            timestamp: "2024-01-01T00:00:00Z".to_string(),
            total_bandwidth_sent: 1000,
            total_bandwidth_received: 2000,
            total_packets: 100,
            connection_count: 5,
            uptime_seconds: 3600,
            processes: vec![],
            connections: vec![],
        };

        let json = serde_json::to_string(&data).unwrap();
        assert!(json.contains("timestamp"));
        assert!(json.contains("total_bandwidth_sent"));
    }
}
