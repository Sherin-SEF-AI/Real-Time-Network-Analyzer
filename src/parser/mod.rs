use anyhow::{Context, Result};
use pnet_packet::ethernet::{EtherTypes, EthernetPacket};
use pnet_packet::ip::{IpNextHeaderProtocol, IpNextHeaderProtocols};
use pnet_packet::ipv4::Ipv4Packet;
use pnet_packet::ipv6::Ipv6Packet;
use pnet_packet::tcp::TcpPacket;
use pnet_packet::udp::UdpPacket;
use pnet_packet::Packet;
use std::net::IpAddr;
use std::time::SystemTime;

use crate::types::{ConnectionKey, PacketInfo, Protocol};

pub struct PacketParser;

impl PacketParser {
    pub fn new() -> Self {
        Self
    }

    /// Parse a raw packet and extract connection information
    pub fn parse(&self, data: &[u8]) -> Result<PacketInfo> {
        let ethernet = EthernetPacket::new(data).context("Invalid Ethernet packet")?;

        match ethernet.get_ethertype() {
            EtherTypes::Ipv4 => self.parse_ipv4(ethernet.payload()),
            EtherTypes::Ipv6 => self.parse_ipv6(ethernet.payload()),
            _ => anyhow::bail!("Unsupported ethernet type"),
        }
    }

    fn parse_ipv4(&self, data: &[u8]) -> Result<PacketInfo> {
        let ipv4 = Ipv4Packet::new(data).context("Invalid IPv4 packet")?;

        let src_ip = IpAddr::V4(ipv4.get_source());
        let dst_ip = IpAddr::V4(ipv4.get_destination());
        let protocol = Protocol::from_u8(ipv4.get_next_level_protocol().0);
        let size = ipv4.get_total_length() as usize;

        let (src_port, dst_port) = self.extract_ports(ipv4.get_next_level_protocol(), ipv4.payload())?;

        Ok(PacketInfo {
            connection: ConnectionKey {
                src_ip,
                src_port,
                dst_ip,
                dst_port,
                protocol,
            },
            size,
            timestamp: SystemTime::now(),
            is_outbound: self.is_local_ip(src_ip),
        })
    }

    fn parse_ipv6(&self, data: &[u8]) -> Result<PacketInfo> {
        let ipv6 = Ipv6Packet::new(data).context("Invalid IPv6 packet")?;

        let src_ip = IpAddr::V6(ipv6.get_source());
        let dst_ip = IpAddr::V6(ipv6.get_destination());
        let protocol = Protocol::from_u8(ipv6.get_next_header().0);
        let size = ipv6.get_payload_length() as usize + 40; // IPv6 header is 40 bytes

        let (src_port, dst_port) = self.extract_ports(ipv6.get_next_header(), ipv6.payload())?;

        Ok(PacketInfo {
            connection: ConnectionKey {
                src_ip,
                src_port,
                dst_ip,
                dst_port,
                protocol,
            },
            size,
            timestamp: SystemTime::now(),
            is_outbound: self.is_local_ip(src_ip),
        })
    }

    fn extract_ports(
        &self,
        protocol: IpNextHeaderProtocol,
        payload: &[u8],
    ) -> Result<(u16, u16)> {
        match protocol {
            IpNextHeaderProtocols::Tcp => {
                let tcp = TcpPacket::new(payload).context("Invalid TCP packet")?;
                Ok((tcp.get_source(), tcp.get_destination()))
            }
            IpNextHeaderProtocols::Udp => {
                let udp = UdpPacket::new(payload).context("Invalid UDP packet")?;
                Ok((udp.get_source(), udp.get_destination()))
            }
            _ => Ok((0, 0)), // ICMP and others don't have ports
        }
    }

    fn is_local_ip(&self, ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(addr) => {
                let octets = addr.octets();
                // Private IP ranges: 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16
                octets[0] == 10
                    || (octets[0] == 172 && octets[1] >= 16 && octets[1] <= 31)
                    || (octets[0] == 192 && octets[1] == 168)
                    || addr.is_loopback()
            }
            IpAddr::V6(addr) => addr.is_loopback() || addr.segments()[0] == 0xfc00 || addr.segments()[0] == 0xfd00,
        }
    }
}
