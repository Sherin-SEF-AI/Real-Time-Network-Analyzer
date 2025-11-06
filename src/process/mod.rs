use anyhow::{Context, Result};
use dashmap::DashMap;
use procfs::process::{FDTarget, Process};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, error, warn};

use crate::aggregator::NetworkState;
use crate::parser::Protocol;

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: i32,
    pub name: String,
    pub cmdline: String,
    pub exe: String,
}

impl ProcessInfo {
    pub fn display_name(&self) -> String {
        if !self.name.is_empty() {
            self.name.clone()
        } else {
            format!("PID {}", self.pid)
        }
    }
}

/// Maps socket inodes to process information
pub struct ProcessResolver {
    /// Cache of inode -> ProcessInfo
    inode_to_process: DashMap<u64, ProcessInfo>,
    /// Cache of connection key -> ProcessInfo
    connection_cache: DashMap<String, ProcessInfo>,
}

impl ProcessResolver {
    pub fn new() -> Self {
        Self {
            inode_to_process: DashMap::new(),
            connection_cache: DashMap::new(),
        }
    }

    /// Scan /proc to build inode -> PID mapping
    pub fn scan_processes(&self) -> Result<()> {
        let processes = procfs::process::all_processes()
            .context("Failed to read processes")?;

        for process in processes {
            if let Ok(process) = process {
                self.scan_process(&process);
            }
        }

        debug!("Scanned processes, found {} socket inodes", self.inode_to_process.len());
        Ok(())
    }

    fn scan_process(&self, process: &Process) {
        let pid = process.pid;

        // Get process name
        let name = process.stat()
            .ok()
            .map(|s| s.comm)
            .unwrap_or_else(|| format!("PID {}", pid));

        // Get command line
        let cmdline = process.cmdline()
            .ok()
            .map(|c| c.join(" "))
            .unwrap_or_default();

        // Get executable path
        let exe = process.exe()
            .ok()
            .and_then(|p| p.to_str().map(|s| s.to_string()))
            .unwrap_or_default();

        let proc_info = ProcessInfo {
            pid,
            name,
            cmdline,
            exe,
        };

        // Scan file descriptors for sockets
        if let Ok(fds) = process.fd() {
            for fd in fds {
                if let Ok(fd) = fd {
                    if let FDTarget::Socket(inode) = fd.target {
                        self.inode_to_process.insert(inode, proc_info.clone());
                    }
                }
            }
        }
    }

    /// Get process info for a given connection
    pub fn get_process_for_connection(
        &self,
        src_addr: IpAddr,
        src_port: Option<u16>,
        dst_addr: IpAddr,
        dst_port: Option<u16>,
        protocol: &Protocol,
    ) -> Option<ProcessInfo> {
        // First check cache
        let conn_key = format!(
            "{}:{}->{}:{}:{}",
            src_addr,
            src_port.unwrap_or(0),
            dst_addr,
            dst_port.unwrap_or(0),
            protocol.as_str()
        );

        if let Some(info) = self.connection_cache.get(&conn_key) {
            return Some(info.clone());
        }

        // Try to find in /proc/net/tcp or /proc/net/udp
        let inode = self.find_socket_inode(src_addr, src_port, dst_addr, dst_port, protocol)?;

        // Look up process by inode
        let proc_info = self.inode_to_process.get(&inode)?;
        let proc_info = proc_info.clone();

        // Cache for future lookups
        self.connection_cache.insert(conn_key, proc_info.clone());

        Some(proc_info)
    }

    fn find_socket_inode(
        &self,
        local_addr: IpAddr,
        local_port: Option<u16>,
        remote_addr: IpAddr,
        remote_port: Option<u16>,
        protocol: &Protocol,
    ) -> Option<u64> {
        match protocol {
            Protocol::TCP => self.find_tcp_socket(local_addr, local_port, remote_addr, remote_port),
            Protocol::UDP => self.find_udp_socket(local_addr, local_port),
            _ => None,
        }
    }

    fn find_tcp_socket(
        &self,
        local_addr: IpAddr,
        local_port: Option<u16>,
        remote_addr: IpAddr,
        remote_port: Option<u16>,
    ) -> Option<u64> {
        let tcp_entries = procfs::net::tcp().ok()?;

        for entry in tcp_entries {
            if self.matches_tcp_entry(&entry, local_addr, local_port, remote_addr, remote_port) {
                return Some(entry.inode);
            }
        }

        // Try IPv6
        if let Ok(tcp6_entries) = procfs::net::tcp6() {
            for entry in tcp6_entries {
                if self.matches_tcp6_entry(&entry, local_addr, local_port, remote_addr, remote_port) {
                    return Some(entry.inode);
                }
            }
        }

        None
    }

    fn matches_tcp_entry(
        &self,
        entry: &procfs::net::TcpNetEntry,
        local_addr: IpAddr,
        local_port: Option<u16>,
        remote_addr: IpAddr,
        remote_port: Option<u16>,
    ) -> bool {
        // Convert entry addresses
        let entry_local_addr = IpAddr::V4(Ipv4Addr::from(entry.local_address.ip().to_be()));
        let entry_remote_addr = IpAddr::V4(Ipv4Addr::from(entry.remote_address.ip().to_be()));

        entry_local_addr == local_addr
            && entry.local_address.port() == local_port.unwrap_or(0)
            && entry_remote_addr == remote_addr
            && entry.remote_address.port() == remote_port.unwrap_or(0)
    }

    fn matches_tcp6_entry(
        &self,
        entry: &procfs::net::TcpNetEntry,
        local_addr: IpAddr,
        local_port: Option<u16>,
        remote_addr: IpAddr,
        remote_port: Option<u16>,
    ) -> bool {
        // For IPv6, we need to handle the address conversion differently
        // This is a simplified version
        entry.local_address.port() == local_port.unwrap_or(0)
            && entry.remote_address.port() == remote_port.unwrap_or(0)
    }

    fn find_udp_socket(
        &self,
        local_addr: IpAddr,
        local_port: Option<u16>,
    ) -> Option<u64> {
        let udp_entries = procfs::net::udp().ok()?;

        for entry in udp_entries {
            let entry_local_addr = IpAddr::V4(Ipv4Addr::from(entry.local_address.ip().to_be()));

            if entry_local_addr == local_addr && entry.local_address.port() == local_port.unwrap_or(0) {
                return Some(entry.inode);
            }
        }

        // Try IPv6
        if let Ok(udp6_entries) = procfs::net::udp6() {
            for entry in udp6_entries {
                if entry.local_address.port() == local_port.unwrap_or(0) {
                    return Some(entry.inode);
                }
            }
        }

        None
    }

    /// Clear stale cache entries
    pub fn clear_cache(&self) {
        self.connection_cache.clear();
    }
}

/// Background task that periodically updates process information
pub async fn start_resolver(state: Arc<RwLock<NetworkState>>) -> Result<()> {
    let resolver = Arc::new(ProcessResolver::new());

    // Initial scan
    if let Err(e) = resolver.scan_processes() {
        error!("Initial process scan failed: {}", e);
    }

    loop {
        tokio::time::sleep(Duration::from_secs(5)).await;

        // Rescan processes
        if let Err(e) = resolver.scan_processes() {
            warn!("Process scan failed: {}", e);
        }

        // Update state with process information
        let mut state_guard = state.write().await;
        state_guard.set_resolver(Arc::clone(&resolver));

        // Clear connection cache periodically to avoid stale data
        resolver.clear_cache();

        debug!("Process resolver updated");
    }
}
