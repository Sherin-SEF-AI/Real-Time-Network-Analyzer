# NetFlow - Real-time Network Traffic Analyzer

A powerful Linux CLI/TUI application that monitors network traffic in real-time, showing active connections, bandwidth usage per application, and traffic visualization. Think of it as a combination of `iftop`, `nethogs`, and `wireshark` but with better UX and per-process tracking.

![NetFlow Demo](docs/demo.gif)

## Features

✨ **Real-time Traffic Monitoring**
- Capture all network packets using libpcap
- Parse TCP/UDP/ICMP protocols
- Track connections (5-tuple: src_ip, src_port, dst_ip, dst_port, protocol)
- Calculate bandwidth in real-time (bytes/sec) per connection and per process

🔍 **Process Association**
- Map network connections to running processes using `/proc`
- Extract process name, PID, and command line
- Handle short-lived connections with intelligent caching

📊 **Interactive TUI**
- **Process View**: List of processes with their bandwidth usage (sortable)
- **Connection View**: Detailed list of active connections
- Real-time statistics (total up/down speed, packet count, active connections)
- Keyboard navigation with vim-style bindings

💾 **Data Export**
- Export current snapshot to JSON or CSV
- Log traffic history to file
- Generate reports for analysis

## Requirements

- **OS**: Linux (kernel 2.6+)
- **Privileges**: Root or `CAP_NET_RAW` capability
- **Dependencies**: libpcap, Rust toolchain (for building)

## Installation

### Option 1: Build from Source

```bash
# Clone the repository
git clone https://github.com/yourusername/Real-Time-Network-Analyzer.git
cd Real-Time-Network-Analyzer

# Build the project
cargo build --release

# Install binary
sudo cp target/release/netflow /usr/local/bin/

# Set capabilities (allows running without sudo)
sudo setcap cap_net_raw+ep /usr/local/bin/netflow
```

### Option 2: Using Cargo

```bash
cargo install --path .
sudo setcap cap_net_raw+ep ~/.cargo/bin/netflow
```

## Usage

### Basic Usage

Run with default settings (requires root or CAP_NET_RAW):

```bash
sudo netflow
```

Or if you set capabilities:

```bash
netflow
```

### List Network Interfaces

```bash
netflow list
```

### Specify Interface

```bash
netflow -i eth0
```

### Export Data

Export connections to JSON on exit:

```bash
netflow --export-json connections.json
```

Export to CSV:

```bash
netflow --export-csv connections.csv
```

### Advanced Options

```bash
netflow -i wlan0 -w 10 -t 120 -v
```

Options:
- `-i, --interface <NAME>`: Network interface to capture on (default: auto-detect)
- `-w, --window <SECS>`: Bandwidth calculation window in seconds (default: 5)
- `-t, --timeout <SECS>`: Connection timeout in seconds (default: 60)
- `-v, --verbose`: Enable verbose logging

## Keyboard Controls

### Navigation
- `↑` / `k` - Scroll up
- `↓` / `j` - Scroll down
- `PgUp` / `PgDn` - Page up/down
- `Home` - Scroll to top

### Views
- `1` - Process view (default)
- `2` - Connection view
- `h` / `F1` - Help screen

### Other
- `q` - Quit application

## Architecture

```
┌─────────────────┐
│  Packet Capture │  (libpcap - raw sockets)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Protocol Parser │  (TCP/UDP/ICMP decoder)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│Process Resolver │  (maps sockets → PIDs via /proc)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│Traffic Aggregator│  (calculates bandwidth, maintains state)
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  TUI Renderer   │  (displays data with ratatui)
└─────────────────┘
         │
         ▼
┌─────────────────┐
│  Export/Logging │  (optional persistence)
└─────────────────┘
```

## How It Works

1. **Packet Capture**: Raw packets are captured using libpcap from the specified network interface
2. **Protocol Parsing**: Ethernet → IP → TCP/UDP headers are parsed to extract connection 5-tuples
3. **Process Association**:
   - Read `/proc/net/tcp` and `/proc/net/udp` to get socket inodes
   - Scan `/proc/{pid}/fd/` to map inodes to PIDs
   - Cache mappings for performance
4. **Traffic Aggregation**:
   - Maintain connection state table
   - Calculate bandwidth over time windows
   - Group connections by process
5. **Visualization**: Display live updates in an interactive TUI

## Project Structure

```
Real-Time-Network-Analyzer/
├── src/
│   ├── capture/      # Packet capture logic (libpcap)
│   ├── parser/       # Protocol parsers (TCP/UDP/ICMP)
│   ├── process/      # Process association (/proc mapping)
│   ├── aggregator/   # Stats calculation & bandwidth tracking
│   ├── ui/           # TUI components (ratatui)
│   ├── filter/       # Filtering engine
│   ├── export/       # Data export (JSON/CSV)
│   ├── types.rs      # Core data structures
│   └── main.rs       # Entry point & CLI
├── config/           # Configuration files
├── tests/            # Unit and integration tests
├── docs/             # Documentation
├── Cargo.toml        # Rust dependencies
└── README.md         # This file
```

## Tech Stack

- **Language**: Rust 🦀
- **Packet Capture**: libpcap, pnet
- **TUI**: ratatui, crossterm
- **Async Runtime**: tokio
- **Process Info**: procfs, sysinfo
- **CLI**: clap
- **Serialization**: serde, serde_json, csv

## Performance Considerations

- **Packet Sampling**: For high-traffic scenarios, consider implementing sampling
- **Multi-threading**: Packet capture, parsing, and UI run in separate threads
- **Caching**: Process/socket mappings are cached with periodic refresh
- **Memory Management**: Stale connections are automatically cleaned up based on timeout

## Troubleshooting

### Permission Denied

If you get permission errors:

```bash
# Option 1: Run with sudo
sudo netflow

# Option 2: Set capabilities
sudo setcap cap_net_raw+ep /path/to/netflow
```

### No Packets Captured

1. Check if interface exists: `netflow list`
2. Verify interface is up: `ip link show`
3. Try specifying interface explicitly: `netflow -i eth0`

### Process Names Show as "Unknown"

This can happen if:
- The process terminated before resolution
- Insufficient permissions to read `/proc/{pid}/`
- The connection is not associated with a local process (incoming connections)

## Future Enhancements

- [ ] Historical analysis mode (analyze pcap files)
- [ ] Alert system (notify on unusual bandwidth)
- [ ] Web dashboard in addition to TUI
- [ ] GeoIP integration (show location of external IPs)
- [ ] Advanced filtering (regex, bandwidth thresholds)
- [ ] Docker container traffic analysis
- [ ] Network policy suggestions
- [ ] Integration with firewall rules

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Acknowledgments

- Inspired by `iftop`, `nethogs`, and `wireshark`
- Built with the amazing Rust ecosystem
- Thanks to all contributors

## Support

If you encounter any issues or have questions, please:
- Open an issue on GitHub
- Check existing issues for solutions
- Review the troubleshooting section above

---

**Note**: This tool requires root privileges or CAP_NET_RAW capability to capture network packets. Use responsibly and in accordance with your local laws and regulations.
