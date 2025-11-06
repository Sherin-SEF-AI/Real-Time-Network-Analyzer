use anyhow::{Context, Result};
use pcap::{Active, Capture, Device};
use std::sync::mpsc;
use std::thread;

use crate::types::PacketInfo;

pub struct PacketCapture {
    device: Device,
}

impl PacketCapture {
    /// Create a new packet capture instance
    pub fn new(interface: Option<String>) -> Result<Self> {
        let device = if let Some(name) = interface {
            Device::list()?
                .into_iter()
                .find(|d| d.name == name)
                .context(format!("Interface {} not found", name))?
        } else {
            Device::lookup()?.context("No default device found")?
        };

        log::info!("Using network interface: {}", device.name);
        Ok(Self { device })
    }

    /// List available network interfaces
    pub fn list_interfaces() -> Result<Vec<Device>> {
        Device::list().context("Failed to list network interfaces")
    }

    /// Start capturing packets and send them through the channel
    pub fn start_capture(
        self,
        tx: mpsc::Sender<Vec<u8>>,
    ) -> Result<thread::JoinHandle<Result<()>>> {
        let handle = thread::spawn(move || -> Result<()> {
            let mut cap = Capture::from_device(self.device)?
                .promisc(true)
                .snaplen(65535)
                .timeout(1000)
                .open()?;

            log::info!("Packet capture started");

            loop {
                match cap.next_packet() {
                    Ok(packet) => {
                        if tx.send(packet.data.to_vec()).is_err() {
                            log::warn!("Receiver dropped, stopping capture");
                            break;
                        }
                    }
                    Err(pcap::Error::TimeoutExpired) => continue,
                    Err(e) => {
                        log::error!("Packet capture error: {}", e);
                        return Err(e.into());
                    }
                }
            }

            Ok(())
        });

        Ok(handle)
    }

    /// Get the device name
    pub fn device_name(&self) -> &str {
        &self.device.name
    }
}
