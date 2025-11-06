mod capture;
mod parser;
mod process;
mod aggregator;
mod ui;
mod filter;
mod export;

use anyhow::Result;
use clap::Parser as ClapParser;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};
use tracing_subscriber;

#[derive(ClapParser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Network interface to monitor (e.g., eth0, wlan0)
    #[arg(short, long)]
    interface: Option<String>,

    /// Enable promiscuous mode
    #[arg(short, long, default_value = "false")]
    promiscuous: bool,

    /// Filter expression (BPF syntax)
    #[arg(short, long)]
    filter: Option<String>,

    /// Export to file (JSON or CSV)
    #[arg(short, long)]
    export: Option<String>,

    /// Refresh interval in milliseconds
    #[arg(short, long, default_value = "1000")]
    refresh: u64,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    if args.debug {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::INFO)
            .init();
    }

    info!("Starting NetFlow - Real-time Network Traffic Analyzer");

    // Check for root privileges
    if !nix::unistd::Uid::effective().is_root() {
        error!("This program requires root privileges to capture packets.");
        error!("Please run with sudo or set CAP_NET_RAW capability.");
        std::process::exit(1);
    }

    // Determine network interface
    let interface = match args.interface {
        Some(iface) => iface,
        None => capture::get_default_interface()?,
    };

    info!("Monitoring interface: {}", interface);

    // Create shared state
    let state = Arc::new(RwLock::new(aggregator::NetworkState::new()));

    // Start packet capture
    let capture_handle = {
        let state = Arc::clone(&state);
        let iface = interface.clone();
        let filter = args.filter.clone();
        let promiscuous = args.promiscuous;

        tokio::spawn(async move {
            if let Err(e) = capture::start_capture(iface, promiscuous, filter, state).await {
                error!("Capture error: {}", e);
            }
        })
    };

    // Start process resolver
    let process_handle = {
        let state = Arc::clone(&state);

        tokio::spawn(async move {
            if let Err(e) = process::start_resolver(state).await {
                error!("Process resolver error: {}", e);
            }
        })
    };

    // Start UI or export mode
    if let Some(export_path) = args.export {
        // Export mode
        info!("Running in export mode, output to: {}", export_path);
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;

        let snapshot = state.read().await;
        export::export_snapshot(&snapshot, &export_path)?;

        info!("Export complete");
    } else {
        // Interactive TUI mode
        if let Err(e) = ui::run_tui(state, args.refresh).await {
            error!("UI error: {}", e);
        }
    }

    // Cleanup
    capture_handle.abort();
    process_handle.abort();

    Ok(())
}

// Simple nix dependency for uid check
mod nix {
    pub mod unistd {
        pub struct Uid(u32);

        impl Uid {
            pub fn effective() -> Self {
                Uid(unsafe { libc::geteuid() })
            }

            pub fn is_root(&self) -> bool {
                self.0 == 0
            }
        }
    }
}
