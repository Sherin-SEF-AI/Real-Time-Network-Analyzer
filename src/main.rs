mod aggregator;
mod capture;
mod export;
mod filter;
mod parser;
mod process;
mod types;
mod ui;

use anyhow::{Context, Result};
use clap::{Parser as ClapParser, Subcommand};
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use aggregator::TrafficAggregator;
use capture::PacketCapture;
use parser::PacketParser;

#[derive(ClapParser)]
#[command(name = "netflow")]
#[command(author = "NetFlow Contributors")]
#[command(version = "0.1.0")]
#[command(about = "Real-time network traffic analyzer with process tracking", long_about = None)]
struct Cli {
    /// Network interface to capture on (default: auto-detect)
    #[arg(short, long)]
    interface: Option<String>,

    /// Bandwidth calculation window in seconds
    #[arg(short, long, default_value = "5")]
    window: u64,

    /// Connection timeout in seconds
    #[arg(short, long, default_value = "60")]
    timeout: u64,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List available network interfaces
    List,

    /// Capture and display traffic (default mode)
    Capture {
        /// Export connections to JSON file on exit
        #[arg(long)]
        export_json: Option<PathBuf>,

        /// Export connections to CSV file on exit
        #[arg(long)]
        export_csv: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Setup logging
    if cli.verbose {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    } else {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
    }

    // Check if we're root (required for packet capture)
    #[cfg(target_os = "linux")]
    {
        let euid = unsafe { libc::geteuid() };
        if euid != 0 {
            eprintln!("Error: This program requires root privileges or CAP_NET_RAW capability.");
            eprintln!("Please run with sudo or set capabilities:");
            eprintln!("  sudo setcap cap_net_raw+ep /path/to/netflow");
            std::process::exit(1);
        }
    }

    match cli.command {
        Some(Commands::List) => list_interfaces(),
        Some(Commands::Capture {
            export_json,
            export_csv,
        }) => run_capture(cli.interface, cli.window, cli.timeout, export_json, export_csv),
        None => run_capture(cli.interface, cli.window, cli.timeout, None, None),
    }
}

fn list_interfaces() -> Result<()> {
    println!("Available network interfaces:");
    println!("{:-<50}", "");

    let devices = PacketCapture::list_interfaces()?;

    for device in devices {
        println!("Name: {}", device.name);
        if let Some(desc) = device.desc {
            println!("  Description: {}", desc);
        }
        for addr in &device.addresses {
            println!("  Address: {}", addr.addr);
        }
        println!();
    }

    Ok(())
}

fn run_capture(
    interface: Option<String>,
    window_secs: u64,
    timeout_secs: u64,
    export_json: Option<PathBuf>,
    export_csv: Option<PathBuf>,
) -> Result<()> {
    println!("Starting NetFlow - Real-time Network Traffic Analyzer");
    println!("Press 'q' to quit, 'h' for help");
    println!();

    // Create packet capture
    let capture = PacketCapture::new(interface)?;
    println!("Capturing on interface: {}", capture.device_name());

    // Create channels for packet processing pipeline
    let (tx_raw, rx_raw) = mpsc::channel::<Vec<u8>>();

    // Start packet capture thread
    let capture_handle = capture
        .start_capture(tx_raw)
        .context("Failed to start packet capture")?;

    // Create traffic aggregator
    let aggregator = Arc::new(Mutex::new(TrafficAggregator::new(window_secs)));

    // Start packet processing thread
    let agg_clone = Arc::clone(&aggregator);
    let process_handle = thread::spawn(move || -> Result<()> {
        let parser = PacketParser::new();

        for raw_packet in rx_raw {
            // Parse packet
            match parser.parse(&raw_packet) {
                Ok(packet_info) => {
                    // Add to aggregator
                    let mut agg = agg_clone.lock().unwrap();
                    agg.process_packet(packet_info);
                }
                Err(e) => {
                    log::debug!("Failed to parse packet: {}", e);
                }
            }
        }

        Ok(())
    });

    // Start cleanup thread (periodically remove stale connections)
    let agg_clone = Arc::clone(&aggregator);
    let cleanup_handle = thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(10));
            let mut agg = agg_clone.lock().unwrap();
            agg.cleanup_stale_connections(Duration::from_secs(timeout_secs));
            agg.refresh_resolver();
            agg.reset_window();
        }
    });

    // Give it a moment to capture some packets
    thread::sleep(Duration::from_secs(1));

    // Run UI (blocks until user quits)
    {
        let agg = aggregator.lock().unwrap();
        ui::run_ui(&agg)?;
    }

    // Export data if requested
    if let Some(json_path) = export_json {
        let agg = aggregator.lock().unwrap();
        let connections = agg.get_connections();
        export::export_connections_json(&connections, &json_path)?;
        println!("Exported connections to {:?}", json_path);
    }

    if let Some(csv_path) = export_csv {
        let agg = aggregator.lock().unwrap();
        let connections = agg.get_connections();
        export::export_connections_csv(&connections, &csv_path)?;
        println!("Exported connections to {:?}", csv_path);
    }

    println!("Shutting down...");

    // Note: We're not properly joining threads here since we'd need to send a shutdown signal
    // For now, the program will exit when main returns

    Ok(())
}
