use anyhow::{Context, Result, anyhow};
use pcap::{Active, Capture, Device};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info};

use crate::aggregator::NetworkState;
use crate::parser::{parse_packet, PacketInfo};

/// Get the default network interface
pub fn get_default_interface() -> Result<String> {
    let devices = Device::list()?;

    // Try to find a non-loopback device that's up
    for device in devices.iter() {
        if device.name != "lo" && device.name != "any" {
            info!("Found default interface: {}", device.name);
            return Ok(device.name.clone());
        }
    }

    // Fallback to first available device
    devices
        .first()
        .map(|d| d.name.clone())
        .ok_or_else(|| anyhow!("No network interfaces found"))
}

/// List all available network interfaces
pub fn list_interfaces() -> Result<Vec<Device>> {
    Ok(Device::list()?)
}

/// Start capturing packets on the specified interface
pub async fn start_capture(
    interface: String,
    promiscuous: bool,
    filter: Option<String>,
    state: Arc<RwLock<NetworkState>>,
) -> Result<()> {
    info!(
        "Starting packet capture on {} (promiscuous: {})",
        interface, promiscuous
    );

    // Open the device
    let mut cap = Capture::from_device(interface.as_str())
        .context("Failed to open capture device")?
        .promisc(promiscuous)
        .snaplen(65535)
        .timeout(1000)
        .open()
        .context("Failed to activate capture")?;

    // Apply BPF filter if specified
    if let Some(filter_str) = filter {
        info!("Applying BPF filter: {}", filter_str);
        cap.filter(&filter_str, true)
            .context("Failed to apply BPF filter")?;
    }

    info!("Capture started, processing packets...");

    // Packet processing loop
    loop {
        match cap.next_packet() {
            Ok(packet) => {
                // Parse the packet
                match parse_packet(packet.data) {
                    Ok(Some(packet_info)) => {
                        // Update state with packet information
                        let mut state_guard = state.write().await;
                        state_guard.update_packet(packet_info);
                        debug!(
                            "Captured: {} -> {} ({} bytes)",
                            packet_info.src_addr, packet_info.dst_addr, packet_info.length
                        );
                    }
                    Ok(None) => {
                        // Packet was parsed but not relevant (e.g., non-IP packet)
                        debug!("Skipped non-IP packet");
                    }
                    Err(e) => {
                        debug!("Failed to parse packet: {}", e);
                    }
                }
            }
            Err(pcap::Error::TimeoutExpired) => {
                // This is normal, just continue
                tokio::task::yield_now().await;
                continue;
            }
            Err(e) => {
                error!("Error reading packet: {}", e);
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_interfaces() {
        let interfaces = list_interfaces();
        assert!(interfaces.is_ok());
        let devices = interfaces.unwrap();
        assert!(!devices.is_empty());
    }
}
