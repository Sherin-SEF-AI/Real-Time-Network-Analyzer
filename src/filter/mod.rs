use regex::Regex;
use std::net::IpAddr;

use crate::types::{Connection, Protocol};

/// Filter configuration for connections
#[derive(Debug, Clone)]
pub struct ConnectionFilter {
    /// Filter by process name (regex)
    pub process_name: Option<Regex>,
    /// Filter by PID
    pub pid: Option<u32>,
    /// Filter by protocol
    pub protocol: Option<Protocol>,
    /// Filter by port
    pub port: Option<u16>,
    /// Filter by IP address
    pub ip: Option<IpAddr>,
    /// Exclude loopback traffic
    pub exclude_loopback: bool,
    /// Minimum bandwidth threshold (bytes/sec)
    pub min_bandwidth: Option<f64>,
}

impl ConnectionFilter {
    pub fn new() -> Self {
        Self {
            process_name: None,
            pid: None,
            protocol: None,
            port: None,
            ip: None,
            exclude_loopback: false,
            min_bandwidth: None,
        }
    }

    /// Check if a connection matches the filter
    pub fn matches(&self, conn: &Connection) -> bool {
        // Filter by PID
        if let Some(filter_pid) = self.pid {
            if conn.pid != Some(filter_pid) {
                return false;
            }
        }

        // Filter by process name
        if let Some(ref regex) = self.process_name {
            if let Some(ref name) = conn.process_name {
                if !regex.is_match(name) {
                    return false;
                }
            } else {
                return false;
            }
        }

        // Filter by protocol
        if let Some(filter_protocol) = self.protocol {
            if conn.key.protocol != filter_protocol {
                return false;
            }
        }

        // Filter by port
        if let Some(filter_port) = self.port {
            if conn.key.src_port != filter_port && conn.key.dst_port != filter_port {
                return false;
            }
        }

        // Filter by IP
        if let Some(filter_ip) = self.ip {
            if conn.key.src_ip != filter_ip && conn.key.dst_ip != filter_ip {
                return false;
            }
        }

        // Exclude loopback
        if self.exclude_loopback {
            if conn.key.src_ip.is_loopback() || conn.key.dst_ip.is_loopback() {
                return false;
            }
        }

        true
    }

    /// Builder methods
    pub fn with_process_name(mut self, pattern: &str) -> Result<Self, regex::Error> {
        self.process_name = Some(Regex::new(pattern)?);
        Ok(self)
    }

    pub fn with_pid(mut self, pid: u32) -> Self {
        self.pid = Some(pid);
        self
    }

    pub fn with_protocol(mut self, protocol: Protocol) -> Self {
        self.protocol = Some(protocol);
        self
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }

    pub fn with_ip(mut self, ip: IpAddr) -> Self {
        self.ip = Some(ip);
        self
    }

    pub fn exclude_loopback(mut self) -> Self {
        self.exclude_loopback = true;
        self
    }

    pub fn with_min_bandwidth(mut self, min_bw: f64) -> Self {
        self.min_bandwidth = Some(min_bw);
        self
    }
}

impl Default for ConnectionFilter {
    fn default() -> Self {
        Self::new()
    }
}
