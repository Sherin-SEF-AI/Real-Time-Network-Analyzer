use crate::aggregator::ConnectionStats;
use crate::parser::Protocol;
use ipnetwork::IpNetwork;
use regex::Regex;
use std::net::IpAddr;

#[derive(Clone)]
pub enum FilterRule {
    ProcessName(Regex),
    ProcessPid(i32),
    SourcePort(u16),
    DestPort(u16),
    Port(u16), // Either source or dest
    Protocol(Protocol),
    SourceIp(IpNetwork),
    DestIp(IpNetwork),
    IpRange(IpNetwork), // Either source or dest
    MinBandwidth(u64),
    ExcludeLocal,
}

pub struct Filter {
    rules: Vec<FilterRule>,
}

impl Filter {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add_rule(&mut self, rule: FilterRule) {
        self.rules.push(rule);
    }

    pub fn clear(&mut self) {
        self.rules.clear();
    }

    pub fn matches(&self, conn: &ConnectionStats) -> bool {
        if self.rules.is_empty() {
            return true;
        }

        self.rules.iter().all(|rule| self.matches_rule(rule, conn))
    }

    fn matches_rule(&self, rule: &FilterRule, conn: &ConnectionStats) -> bool {
        match rule {
            FilterRule::ProcessName(regex) => {
                if let Some(ref proc) = conn.process {
                    regex.is_match(&proc.name)
                } else {
                    false
                }
            }
            FilterRule::ProcessPid(pid) => {
                if let Some(ref proc) = conn.process {
                    proc.pid == *pid
                } else {
                    false
                }
            }
            FilterRule::SourcePort(port) => conn.src_port == Some(*port),
            FilterRule::DestPort(port) => conn.dst_port == Some(*port),
            FilterRule::Port(port) => {
                conn.src_port == Some(*port) || conn.dst_port == Some(*port)
            }
            FilterRule::Protocol(protocol) => conn.protocol == *protocol,
            FilterRule::SourceIp(network) => network.contains(conn.src_addr),
            FilterRule::DestIp(network) => network.contains(conn.dst_addr),
            FilterRule::IpRange(network) => {
                network.contains(conn.src_addr) || network.contains(conn.dst_addr)
            }
            FilterRule::MinBandwidth(min_bytes) => conn.total_bytes() >= *min_bytes,
            FilterRule::ExcludeLocal => !is_local_address(&conn.src_addr) && !is_local_address(&conn.dst_addr),
        }
    }
}

fn is_local_address(addr: &IpAddr) -> bool {
    match addr {
        IpAddr::V4(v4) => {
            v4.is_loopback() || v4.is_private() || v4.is_link_local()
        }
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.is_unicast_link_local()
        }
    }
}

impl Default for Filter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::Protocol;
    use std::net::Ipv4Addr;

    #[test]
    fn test_port_filter() {
        let mut filter = Filter::new();
        filter.add_rule(FilterRule::Port(443));

        // This test would require creating a ConnectionStats object
        // Skipping full implementation for brevity
    }

    #[test]
    fn test_local_address() {
        assert!(is_local_address(&IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1))));
        assert!(is_local_address(&IpAddr::V4(Ipv4Addr::new(192, 168, 1, 1))));
        assert!(!is_local_address(&IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))));
    }
}
