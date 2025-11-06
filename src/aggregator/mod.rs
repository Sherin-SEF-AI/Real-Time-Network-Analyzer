use crate::parser::{PacketInfo, Protocol};
use crate::process::{ProcessInfo, ProcessResolver};
use dashmap::DashMap;
use std::collections::{HashMap, VecDeque};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

const BANDWIDTH_WINDOW_SECS: u64 = 5;
const MAX_HISTORY_POINTS: usize = 60; // Keep 60 seconds of history

#[derive(Debug, Clone)]
pub struct ConnectionStats {
    pub src_addr: IpAddr,
    pub dst_addr: IpAddr,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub protocol: Protocol,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub first_seen: Instant,
    pub last_seen: Instant,
    pub process: Option<ProcessInfo>,
}

impl ConnectionStats {
    pub fn new(packet: &PacketInfo) -> Self {
        Self {
            src_addr: packet.src_addr,
            dst_addr: packet.dst_addr,
            src_port: packet.src_port,
            dst_port: packet.dst_port,
            protocol: packet.protocol.clone(),
            bytes_sent: 0,
            bytes_received: 0,
            packets_sent: 0,
            packets_received: 0,
            first_seen: Instant::now(),
            last_seen: Instant::now(),
            process: None,
        }
    }

    pub fn total_bytes(&self) -> u64 {
        self.bytes_sent + self.bytes_received
    }

    pub fn total_packets(&self) -> u64 {
        self.packets_sent + self.packets_received
    }

    pub fn duration(&self) -> Duration {
        self.last_seen.duration_since(self.first_seen)
    }
}

#[derive(Debug, Clone)]
pub struct ProcessStats {
    pub process: ProcessInfo,
    pub connections: Vec<String>, // Connection keys
    pub total_bytes_sent: u64,
    pub total_bytes_received: u64,
    pub bandwidth_history: VecDeque<(Instant, u64, u64)>, // (time, sent, received) per second
}

impl ProcessStats {
    pub fn new(process: ProcessInfo) -> Self {
        Self {
            process,
            connections: Vec::new(),
            total_bytes_sent: 0,
            total_bytes_received: 0,
            bandwidth_history: VecDeque::with_capacity(MAX_HISTORY_POINTS),
        }
    }

    pub fn total_bytes(&self) -> u64 {
        self.total_bytes_sent + self.total_bytes_received
    }

    pub fn current_bandwidth(&self) -> (u64, u64) {
        if self.bandwidth_history.len() < 2 {
            return (0, 0);
        }

        // Calculate bandwidth over last few seconds
        let now = Instant::now();
        let window_start = now - Duration::from_secs(BANDWIDTH_WINDOW_SECS);

        let mut sent = 0u64;
        let mut received = 0u64;

        for (time, s, r) in self.bandwidth_history.iter().rev() {
            if *time < window_start {
                break;
            }
            sent += s;
            received += r;
        }

        // Bytes per second
        (sent / BANDWIDTH_WINDOW_SECS, received / BANDWIDTH_WINDOW_SECS)
    }
}

pub struct NetworkState {
    /// All active connections (key: connection_key)
    connections: DashMap<String, ConnectionStats>,

    /// Process statistics (key: PID)
    processes: DashMap<i32, ProcessStats>,

    /// Process resolver reference
    resolver: Option<Arc<ProcessResolver>>,

    /// Global statistics
    total_bytes_sent: u64,
    total_bytes_received: u64,
    total_packets: u64,
    start_time: Instant,

    /// Bandwidth tracking
    last_bandwidth_update: Instant,
}

impl NetworkState {
    pub fn new() -> Self {
        Self {
            connections: DashMap::new(),
            processes: DashMap::new(),
            resolver: None,
            total_bytes_sent: 0,
            total_bytes_received: 0,
            total_packets: 0,
            start_time: Instant::now(),
            last_bandwidth_update: Instant::now(),
        }
    }

    pub fn set_resolver(&mut self, resolver: Arc<ProcessResolver>) {
        self.resolver = Some(resolver);
    }

    pub fn update_packet(&mut self, packet: PacketInfo) {
        let conn_key = packet.connection_key();
        let reverse_key = packet.reverse_connection_key();

        // Try to find existing connection (either direction)
        let is_outgoing = if let Some(mut conn) = self.connections.get_mut(&conn_key) {
            conn.bytes_sent += packet.length as u64;
            conn.packets_sent += 1;
            conn.last_seen = Instant::now();
            true
        } else if let Some(mut conn) = self.connections.get_mut(&reverse_key) {
            conn.bytes_received += packet.length as u64;
            conn.packets_received += 1;
            conn.last_seen = Instant::now();
            false
        } else {
            // New connection
            let mut conn = ConnectionStats::new(&packet);

            // Try to resolve process
            if let Some(ref resolver) = self.resolver {
                conn.process = resolver.get_process_for_connection(
                    packet.src_addr,
                    packet.src_port,
                    packet.dst_addr,
                    packet.dst_port,
                    &packet.protocol,
                );
            }

            conn.bytes_sent = packet.length as u64;
            conn.packets_sent = 1;

            self.connections.insert(conn_key.clone(), conn);
            true
        };

        // Update global stats
        if is_outgoing {
            self.total_bytes_sent += packet.length as u64;
        } else {
            self.total_bytes_received += packet.length as u64;
        }
        self.total_packets += 1;

        // Update process stats
        self.update_process_stats(&conn_key);

        // Update bandwidth every second
        let now = Instant::now();
        if now.duration_since(self.last_bandwidth_update) >= Duration::from_secs(1) {
            self.update_bandwidth_stats();
            self.last_bandwidth_update = now;
        }
    }

    fn update_process_stats(&mut self, conn_key: &str) {
        if let Some(conn) = self.connections.get(conn_key) {
            if let Some(ref proc_info) = conn.process {
                let pid = proc_info.pid;

                self.processes
                    .entry(pid)
                    .and_modify(|stats| {
                        if !stats.connections.contains(&conn_key.to_string()) {
                            stats.connections.push(conn_key.to_string());
                        }
                        stats.total_bytes_sent = 0;
                        stats.total_bytes_received = 0;

                        // Recalculate totals from all connections
                        for conn_k in &stats.connections {
                            if let Some(c) = self.connections.get(conn_k) {
                                stats.total_bytes_sent += c.bytes_sent;
                                stats.total_bytes_received += c.bytes_received;
                            }
                        }
                    })
                    .or_insert_with(|| {
                        let mut stats = ProcessStats::new(proc_info.clone());
                        stats.connections.push(conn_key.to_string());
                        stats.total_bytes_sent = conn.bytes_sent;
                        stats.total_bytes_received = conn.bytes_received;
                        stats
                    });
            }
        }
    }

    fn update_bandwidth_stats(&mut self) {
        let now = Instant::now();

        for mut entry in self.processes.iter_mut() {
            let stats = entry.value_mut();

            // Calculate delta since last update
            let (sent, received) = if let Some((last_time, last_sent, last_received)) = stats.bandwidth_history.back() {
                let sent_delta = stats.total_bytes_sent.saturating_sub(*last_sent);
                let received_delta = stats.total_bytes_received.saturating_sub(*last_received);
                (sent_delta, received_delta)
            } else {
                (stats.total_bytes_sent, stats.total_bytes_received)
            };

            stats.bandwidth_history.push_back((now, sent, received));

            // Limit history size
            if stats.bandwidth_history.len() > MAX_HISTORY_POINTS {
                stats.bandwidth_history.pop_front();
            }
        }
    }

    pub fn cleanup_stale_connections(&mut self, max_age: Duration) {
        let now = Instant::now();
        let mut to_remove = Vec::new();

        for entry in self.connections.iter() {
            if now.duration_since(entry.last_seen) > max_age {
                to_remove.push(entry.key().clone());
            }
        }

        for key in to_remove {
            self.connections.remove(&key);
        }
    }

    // Accessors for UI
    pub fn get_connections(&self) -> Vec<ConnectionStats> {
        self.connections.iter().map(|e| e.value().clone()).collect()
    }

    pub fn get_processes(&self) -> Vec<ProcessStats> {
        self.processes.iter().map(|e| e.value().clone()).collect()
    }

    pub fn get_total_bandwidth(&self) -> (u64, u64) {
        let duration = self.start_time.elapsed().as_secs().max(1);
        (
            self.total_bytes_sent / duration,
            self.total_bytes_received / duration,
        )
    }

    pub fn get_connection_count(&self) -> usize {
        self.connections.len()
    }

    pub fn get_total_packets(&self) -> u64 {
        self.total_packets
    }

    pub fn get_uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
}
