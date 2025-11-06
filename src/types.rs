use std::net::IpAddr;
use std::time::SystemTime;
use serde::{Deserialize, Serialize};

/// Protocol type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Protocol {
    TCP,
    UDP,
    ICMP,
    Other(u8),
}

impl Protocol {
    pub fn from_u8(value: u8) -> Self {
        match value {
            6 => Protocol::TCP,
            17 => Protocol::UDP,
            1 => Protocol::ICMP,
            other => Protocol::Other(other),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Protocol::TCP => "TCP",
            Protocol::UDP => "UDP",
            Protocol::ICMP => "ICMP",
            Protocol::Other(_) => "OTHER",
        }
    }
}

/// Connection identifier (5-tuple)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConnectionKey {
    pub src_ip: IpAddr,
    pub src_port: u16,
    pub dst_ip: IpAddr,
    pub dst_port: u16,
    pub protocol: Protocol,
}

/// Connection information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub key: ConnectionKey,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub first_seen: SystemTime,
    pub last_seen: SystemTime,
}

impl Connection {
    pub fn new(key: ConnectionKey) -> Self {
        let now = SystemTime::now();
        Self {
            key,
            pid: None,
            process_name: None,
            bytes_sent: 0,
            bytes_received: 0,
            packets_sent: 0,
            packets_received: 0,
            first_seen: now,
            last_seen: now,
        }
    }

    pub fn total_bytes(&self) -> u64 {
        self.bytes_sent + self.bytes_received
    }

    pub fn total_packets(&self) -> u64 {
        self.packets_sent + self.packets_received
    }
}

/// Process statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessStats {
    pub pid: u32,
    pub name: String,
    pub command_line: String,
    pub connections: Vec<ConnectionKey>,
    pub total_bytes_sent: u64,
    pub total_bytes_received: u64,
    pub bandwidth_up: f64,   // bytes/sec
    pub bandwidth_down: f64, // bytes/sec
}

impl ProcessStats {
    pub fn total_bandwidth(&self) -> f64 {
        self.bandwidth_up + self.bandwidth_down
    }
}

/// Packet information
#[derive(Debug, Clone)]
pub struct PacketInfo {
    pub connection: ConnectionKey,
    pub size: usize,
    pub timestamp: SystemTime,
    pub is_outbound: bool,
}
