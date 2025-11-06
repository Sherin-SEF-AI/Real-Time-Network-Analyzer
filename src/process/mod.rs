use anyhow::Result;
use procfs::process::{FDTarget, Process};
use std::collections::HashMap;
use std::net::IpAddr;
use std::path::PathBuf;

use crate::types::{ConnectionKey, Protocol};

/// Maps sockets to process IDs
pub struct ProcessResolver {
    /// Cache of inode -> PID mappings
    inode_cache: HashMap<u64, u32>,
    /// Cache of PID -> process name
    process_cache: HashMap<u32, String>,
}

impl ProcessResolver {
    pub fn new() -> Self {
        Self {
            inode_cache: HashMap::new(),
            process_cache: HashMap::new(),
        }
    }

    /// Resolve which process owns a connection
    pub fn resolve_connection(&mut self, conn: &ConnectionKey) -> Option<(u32, String)> {
        // First try to find the socket inode from /proc/net/tcp or /proc/net/udp
        let inode = match conn.protocol {
            Protocol::TCP => self.find_socket_inode_tcp(conn)?,
            Protocol::UDP => self.find_socket_inode_udp(conn)?,
            _ => return None,
        };

        // Check cache first
        if let Some(&pid) = self.inode_cache.get(&inode) {
            if let Some(name) = self.process_cache.get(&pid) {
                return Some((pid, name.clone()));
            }
        }

        // Scan all processes to find which one owns this inode
        let pid = self.find_process_by_inode(inode)?;
        let name = self.get_process_name(pid);

        // Update caches
        self.inode_cache.insert(inode, pid);
        self.process_cache.insert(pid, name.clone());

        Some((pid, name))
    }

    /// Find socket inode from /proc/net/tcp
    fn find_socket_inode_tcp(&self, conn: &ConnectionKey) -> Option<u64> {
        let tcp = procfs::net::tcp().ok()?;

        for entry in tcp {
            if self.matches_tcp_entry(&entry, conn) {
                return Some(entry.inode);
            }
        }

        // Try TCP6
        let tcp6 = procfs::net::tcp6().ok()?;
        for entry in tcp6 {
            if self.matches_tcp_entry(&entry, conn) {
                return Some(entry.inode);
            }
        }

        None
    }

    /// Find socket inode from /proc/net/udp
    fn find_socket_inode_udp(&self, conn: &ConnectionKey) -> Option<u64> {
        let udp = procfs::net::udp().ok()?;

        for entry in udp {
            if self.matches_udp_entry(&entry, conn) {
                return Some(entry.inode);
            }
        }

        // Try UDP6
        let udp6 = procfs::net::udp6().ok()?;
        for entry in udp6 {
            if self.matches_udp_entry(&entry, conn) {
                return Some(entry.inode);
            }
        }

        None
    }

    fn matches_tcp_entry(&self, entry: &procfs::net::TcpNetEntry, conn: &ConnectionKey) -> bool {
        let local_addr = format!("{}", entry.local_address.ip());
        let remote_addr = format!("{}", entry.remote_address.ip());

        (local_addr == conn.src_ip.to_string() && entry.local_address.port() == conn.src_port)
            || (remote_addr == conn.dst_ip.to_string() && entry.remote_address.port() == conn.dst_port)
    }

    fn matches_udp_entry(&self, entry: &procfs::net::UdpNetEntry, conn: &ConnectionKey) -> bool {
        let local_addr = format!("{}", entry.local_address.ip());

        local_addr == conn.src_ip.to_string() && entry.local_address.port() == conn.src_port
    }

    /// Find which process owns a socket inode by scanning /proc/*/fd/*
    fn find_process_by_inode(&self, inode: u64) -> Option<u32> {
        let all_procs = procfs::process::all_processes().ok()?;

        for proc_result in all_procs {
            if let Ok(process) = proc_result {
                if let Ok(fds) = process.fd() {
                    for fd_result in fds {
                        if let Ok(fd) = fd_result {
                            if let FDTarget::Socket(fd_inode) = fd.target {
                                if fd_inode == inode {
                                    return Some(process.pid as u32);
                                }
                            }
                        }
                    }
                }
            }
        }

        None
    }

    /// Get process name from PID
    fn get_process_name(&self, pid: u32) -> String {
        Process::new(pid as i32)
            .and_then(|p| p.stat())
            .map(|stat| stat.comm)
            .unwrap_or_else(|_| format!("PID {}", pid))
    }

    /// Get detailed process information
    pub fn get_process_info(&self, pid: u32) -> Option<(String, String)> {
        let process = Process::new(pid as i32).ok()?;
        let name = process.stat().ok()?.comm;
        let cmdline = process.cmdline().ok()?.join(" ");
        Some((name, cmdline))
    }

    /// Clear caches (call periodically to avoid stale data)
    pub fn clear_cache(&mut self) {
        self.inode_cache.clear();
        self.process_cache.clear();
    }

    /// Refresh cache by removing entries for processes that no longer exist
    pub fn refresh_cache(&mut self) {
        self.process_cache.retain(|&pid, _| {
            Process::new(pid as i32).is_ok()
        });

        // Remove inode mappings for non-existent processes
        self.inode_cache.retain(|_, &mut pid| {
            Process::new(pid as i32).is_ok()
        });
    }
}
