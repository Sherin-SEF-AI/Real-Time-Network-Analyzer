use std::collections::HashMap;
use std::time::{Duration, SystemTime};

use crate::process::ProcessResolver;
use crate::types::{Connection, ConnectionKey, PacketInfo, ProcessStats};

/// Tracks and aggregates network traffic statistics
pub struct TrafficAggregator {
    /// Active connections
    connections: HashMap<ConnectionKey, Connection>,
    /// Process resolver
    resolver: ProcessResolver,
    /// Bandwidth calculation window (in seconds)
    bandwidth_window: Duration,
    /// Last update time
    last_update: SystemTime,
    /// Total bytes sent/received in last window
    window_bytes_sent: u64,
    window_bytes_received: u64,
}

impl TrafficAggregator {
    pub fn new(bandwidth_window_secs: u64) -> Self {
        Self {
            connections: HashMap::new(),
            resolver: ProcessResolver::new(),
            bandwidth_window: Duration::from_secs(bandwidth_window_secs),
            last_update: SystemTime::now(),
            window_bytes_sent: 0,
            window_bytes_received: 0,
        }
    }

    /// Process a captured packet
    pub fn process_packet(&mut self, packet: PacketInfo) {
        let conn = self
            .connections
            .entry(packet.connection.clone())
            .or_insert_with(|| Connection::new(packet.connection.clone()));

        // Update connection stats
        if packet.is_outbound {
            conn.bytes_sent += packet.size as u64;
            conn.packets_sent += 1;
            self.window_bytes_sent += packet.size as u64;
        } else {
            conn.bytes_received += packet.size as u64;
            conn.packets_received += 1;
            self.window_bytes_received += packet.size as u64;
        }

        conn.last_seen = packet.timestamp;

        // Try to resolve process if not already done
        if conn.pid.is_none() {
            if let Some((pid, name)) = self.resolver.resolve_connection(&packet.connection) {
                conn.pid = Some(pid);
                conn.process_name = Some(name);
            }
        }
    }

    /// Get all active connections
    pub fn get_connections(&self) -> Vec<&Connection> {
        self.connections.values().collect()
    }

    /// Get connections for a specific process
    pub fn get_connections_by_pid(&self, pid: u32) -> Vec<&Connection> {
        self.connections
            .values()
            .filter(|c| c.pid == Some(pid))
            .collect()
    }

    /// Get aggregated process statistics
    pub fn get_process_stats(&self) -> Vec<ProcessStats> {
        let mut stats_map: HashMap<u32, ProcessStats> = HashMap::new();

        let now = SystemTime::now();
        let time_elapsed = now
            .duration_since(self.last_update)
            .unwrap_or(Duration::from_secs(1))
            .as_secs_f64();

        for conn in self.connections.values() {
            if let Some(pid) = conn.pid {
                let stat = stats_map.entry(pid).or_insert_with(|| {
                    let (name, cmdline) = self
                        .resolver
                        .get_process_info(pid)
                        .unwrap_or_else(|| ("Unknown".to_string(), String::new()));

                    ProcessStats {
                        pid,
                        name,
                        command_line: cmdline,
                        connections: Vec::new(),
                        total_bytes_sent: 0,
                        total_bytes_received: 0,
                        bandwidth_up: 0.0,
                        bandwidth_down: 0.0,
                    }
                });

                stat.connections.push(conn.key.clone());
                stat.total_bytes_sent += conn.bytes_sent;
                stat.total_bytes_received += conn.bytes_received;

                // Calculate bandwidth (bytes per second)
                let conn_age = now
                    .duration_since(conn.last_seen)
                    .unwrap_or(Duration::from_secs(0));

                if conn_age < self.bandwidth_window {
                    stat.bandwidth_up += conn.bytes_sent as f64 / time_elapsed;
                    stat.bandwidth_down += conn.bytes_received as f64 / time_elapsed;
                }
            }
        }

        let mut stats: Vec<ProcessStats> = stats_map.into_values().collect();
        stats.sort_by(|a, b| {
            b.total_bandwidth()
                .partial_cmp(&a.total_bandwidth())
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        stats
    }

    /// Get overall statistics
    pub fn get_overall_stats(&self) -> OverallStats {
        let total_connections = self.connections.len();
        let total_bytes_sent: u64 = self.connections.values().map(|c| c.bytes_sent).sum();
        let total_bytes_received: u64 = self.connections.values().map(|c| c.bytes_received).sum();
        let total_packets: u64 = self
            .connections
            .values()
            .map(|c| c.total_packets())
            .sum();

        let now = SystemTime::now();
        let time_elapsed = now
            .duration_since(self.last_update)
            .unwrap_or(Duration::from_secs(1))
            .as_secs_f64();

        OverallStats {
            total_connections,
            total_bytes_sent,
            total_bytes_received,
            total_packets,
            bandwidth_up: self.window_bytes_sent as f64 / time_elapsed,
            bandwidth_down: self.window_bytes_received as f64 / time_elapsed,
        }
    }

    /// Clean up stale connections
    pub fn cleanup_stale_connections(&mut self, max_age: Duration) {
        let now = SystemTime::now();
        self.connections.retain(|_, conn| {
            now.duration_since(conn.last_seen)
                .unwrap_or(Duration::from_secs(0))
                < max_age
        });
    }

    /// Reset bandwidth window counters
    pub fn reset_window(&mut self) {
        self.window_bytes_sent = 0;
        self.window_bytes_received = 0;
        self.last_update = SystemTime::now();
    }

    /// Refresh process resolver cache
    pub fn refresh_resolver(&mut self) {
        self.resolver.refresh_cache();
    }
}

#[derive(Debug, Clone)]
pub struct OverallStats {
    pub total_connections: usize,
    pub total_bytes_sent: u64,
    pub total_bytes_received: u64,
    pub total_packets: u64,
    pub bandwidth_up: f64,
    pub bandwidth_down: f64,
}

impl OverallStats {
    pub fn total_bandwidth(&self) -> f64 {
        self.bandwidth_up + self.bandwidth_down
    }
}
