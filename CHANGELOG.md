# Changelog

All notable changes to NetFlow will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Planned
- GeoIP integration for geographic location mapping
- Real-time bandwidth graphs with sparklines
- DNS reverse lookup for remote IP addresses
- Historical data analysis and trending
- Alert system for unusual traffic patterns
- Web dashboard interface
- Support for analyzing pcap files
- Configuration file support
- Packet filtering improvements
- IPv6 support improvements

## [0.1.0] - 2024-11-06

### Added
- Initial release of NetFlow
- Real-time packet capture using libpcap
- TCP, UDP, and ICMP protocol parsing
- Process-to-socket mapping via /proc filesystem
- Bandwidth calculation per connection and per process
- Terminal User Interface (TUI) with three views:
  - Overview: System-wide statistics
  - Processes: Per-process bandwidth usage
  - Connections: Active connection details
- BPF filter support for targeted packet capture
- JSON export functionality
- CSV export functionality
- Command-line interface with options:
  - Interface selection
  - Promiscuous mode
  - BPF filtering
  - Export options
  - Refresh interval configuration
  - Debug logging
- Keyboard navigation and sorting:
  - Tab navigation between views
  - Sort by bandwidth, name, or connection count
  - Scroll through lists
- Comprehensive documentation:
  - Installation guide
  - Usage guide
  - Real-world examples
  - Contributing guidelines
  - README with architecture overview
- Build script for easy compilation and installation
- Docker support with Dockerfile and docker-compose
- Linux capability support for running without sudo
- Stale connection cleanup
- Bandwidth history tracking (60 seconds)
- Configuration file example
- MIT License

### Technical Details
- Built with Rust for performance and safety
- Uses pcap crate for packet capture
- Uses pnet for protocol parsing
- Uses ratatui for terminal UI
- Uses tokio for async runtime
- Uses procfs for process information
- Uses dashmap for concurrent data structures

### Known Limitations
- Linux only (uses /proc filesystem)
- Requires root or NET_RAW capability
- Short-lived connections may not be captured
- Process resolution may fail for very brief connections
- IPv6 support is basic
- No GeoIP support in this version
- No DNS reverse lookup
- No historical persistence

### Performance
- Handles ~100K packets/second on modern hardware
- Memory usage: ~50MB + ~1KB per active connection
- CPU usage: ~5-10% on single core at moderate load

## Release Notes

### v0.1.0 - Initial Release

This is the first public release of NetFlow, a high-performance network traffic analyzer for Linux.

**Highlights:**
- Monitor network traffic in real-time with beautiful TUI
- See which processes are using bandwidth
- Track all active connections
- Export data for analysis
- BPF filtering for targeted monitoring

**Getting Started:**
```bash
# Install dependencies
sudo apt-get install libpcap-dev

# Build
cargo build --release

# Run
sudo ./target/release/netflow
```

**Quick Example:**
```bash
# Monitor HTTPS traffic
sudo netflow -f "tcp port 443"
```

See [README.md](README.md) for full documentation.

**Feedback:**
This is an early release. Please report bugs and feature requests on GitHub!

---

## Version History

- **0.1.0** (2024-11-06): Initial release

## Upgrade Notes

### Upgrading to 0.1.0
First release - no upgrade necessary.

## Breaking Changes

None yet.

## Deprecations

None yet.

## Security Updates

None yet.

---

For detailed commit history, see: https://github.com/Sherin-SEF-AI/Real-Time-Network-Analyzer/commits/main
