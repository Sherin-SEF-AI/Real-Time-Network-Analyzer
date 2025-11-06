use anyhow::{Result, anyhow};
use pnet_packet::ethernet::{EtherTypes, EthernetPacket};
use pnet_packet::ip::{IpNextHeaderProtocol, IpNextHeaderProtocols};
use pnet_packet::ipv4::Ipv4Packet;
use pnet_packet::ipv6::Ipv6Packet;
use pnet_packet::tcp::TcpPacket;
use pnet_packet::udp::UdpPacket;
use pnet_packet::icmp::IcmpPacket;
use pnet_packet::Packet;
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Protocol {
    TCP,
    UDP,
    ICMP,
    Other(u8),
}

impl Protocol {
    pub fn from_ip_protocol(proto: IpNextHeaderProtocol) -> Self {
        match proto {
            IpNextHeaderProtocols::Tcp => Protocol::TCP,
            IpNextHeaderProtocols::Udp => Protocol::UDP,
            IpNextHeaderProtocols::Icmp => Protocol::ICMP,
            _ => Protocol::Other(proto.0),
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

#[derive(Debug, Clone)]
pub struct PacketInfo {
    pub src_addr: IpAddr,
    pub dst_addr: IpAddr,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub protocol: Protocol,
    pub length: usize,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl PacketInfo {
    /// Create a connection 5-tuple string for tracking
    pub fn connection_key(&self) -> String {
        format!(
            "{}:{}->{}:{}:{}",
            self.src_addr,
            self.src_port.unwrap_or(0),
            self.dst_addr,
            self.dst_port.unwrap_or(0),
            self.protocol.as_str()
        )
    }

    /// Create a reverse connection key (for matching return traffic)
    pub fn reverse_connection_key(&self) -> String {
        format!(
            "{}:{}->{}:{}:{}",
            self.dst_addr,
            self.dst_port.unwrap_or(0),
            self.src_addr,
            self.src_port.unwrap_or(0),
            self.protocol.as_str()
        )
    }
}

/// Parse a raw packet and extract relevant information
pub fn parse_packet(data: &[u8]) -> Result<Option<PacketInfo>> {
    // Parse Ethernet frame
    let ethernet = EthernetPacket::new(data)
        .ok_or_else(|| anyhow!("Failed to parse Ethernet packet"))?;

    match ethernet.get_ethertype() {
        EtherTypes::Ipv4 => parse_ipv4(ethernet.payload()),
        EtherTypes::Ipv6 => parse_ipv6(ethernet.payload()),
        _ => Ok(None), // Not an IP packet
    }
}

fn parse_ipv4(data: &[u8]) -> Result<Option<PacketInfo>> {
    let ipv4 = Ipv4Packet::new(data)
        .ok_or_else(|| anyhow!("Failed to parse IPv4 packet"))?;

    let src_addr = IpAddr::V4(ipv4.get_source());
    let dst_addr = IpAddr::V4(ipv4.get_destination());
    let protocol = Protocol::from_ip_protocol(ipv4.get_next_level_protocol());
    let length = ipv4.get_total_length() as usize;

    let (src_port, dst_port) = match protocol {
        Protocol::TCP => parse_tcp_ports(ipv4.payload()),
        Protocol::UDP => parse_udp_ports(ipv4.payload()),
        _ => (None, None),
    };

    Ok(Some(PacketInfo {
        src_addr,
        dst_addr,
        src_port,
        dst_port,
        protocol,
        length,
        timestamp: chrono::Utc::now(),
    }))
}

fn parse_ipv6(data: &[u8]) -> Result<Option<PacketInfo>> {
    let ipv6 = Ipv6Packet::new(data)
        .ok_or_else(|| anyhow!("Failed to parse IPv6 packet"))?;

    let src_addr = IpAddr::V6(ipv6.get_source());
    let dst_addr = IpAddr::V6(ipv6.get_destination());
    let protocol = Protocol::from_ip_protocol(ipv6.get_next_header());
    let length = ipv6.get_payload_length() as usize + 40; // IPv6 header is 40 bytes

    let (src_port, dst_port) = match protocol {
        Protocol::TCP => parse_tcp_ports(ipv6.payload()),
        Protocol::UDP => parse_udp_ports(ipv6.payload()),
        _ => (None, None),
    };

    Ok(Some(PacketInfo {
        src_addr,
        dst_addr,
        src_port,
        dst_port,
        protocol,
        length,
        timestamp: chrono::Utc::now(),
    }))
}

fn parse_tcp_ports(data: &[u8]) -> (Option<u16>, Option<u16>) {
    if let Some(tcp) = TcpPacket::new(data) {
        (Some(tcp.get_source()), Some(tcp.get_destination()))
    } else {
        (None, None)
    }
}

fn parse_udp_ports(data: &[u8]) -> (Option<u16>, Option<u16>) {
    if let Some(udp) = UdpPacket::new(data) {
        (Some(udp.get_source()), Some(udp.get_destination()))
    } else {
        (None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_display() {
        assert_eq!(Protocol::TCP.as_str(), "TCP");
        assert_eq!(Protocol::UDP.as_str(), "UDP");
        assert_eq!(Protocol::ICMP.as_str(), "ICMP");
    }

    #[test]
    fn test_connection_key() {
        use std::net::Ipv4Addr;

        let packet = PacketInfo {
            src_addr: IpAddr::V4(Ipv4Addr::new(192, 168, 1, 100)),
            dst_addr: IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)),
            src_port: Some(54321),
            dst_port: Some(443),
            protocol: Protocol::TCP,
            length: 100,
            timestamp: chrono::Utc::now(),
        };

        let key = packet.connection_key();
        assert!(key.contains("192.168.1.100"));
        assert!(key.contains("8.8.8.8"));
        assert!(key.contains("54321"));
        assert!(key.contains("443"));
    }
}
