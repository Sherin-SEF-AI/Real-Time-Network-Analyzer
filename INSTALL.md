# Installation Guide

## Prerequisites

### System Requirements
- **Operating System**: Linux (Ubuntu 20.04+, Debian 10+, Fedora 33+, or similar)
- **Kernel**: Linux kernel 2.6 or later
- **Architecture**: x86_64, ARM64

### Required Packages

#### Ubuntu/Debian
```bash
sudo apt update
sudo apt install -y build-essential libpcap-dev pkg-config
```

#### Fedora/RHEL/CentOS
```bash
sudo dnf install -y gcc libpcap-devel pkg-config
```

#### Arch Linux
```bash
sudo pacman -S base-devel libpcap
```

### Rust Toolchain

If you don't have Rust installed:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

## Building from Source

### 1. Clone the Repository

```bash
git clone https://github.com/Sherin-SEF-AI/Real-Time-Network-Analyzer.git
cd Real-Time-Network-Analyzer
```

### 2. Build the Project

#### Debug Build (faster compilation, slower runtime)
```bash
cargo build
```

#### Release Build (recommended for production)
```bash
cargo build --release
```

The binary will be located at:
- Debug: `target/debug/netflow`
- Release: `target/release/netflow`

### 3. Install System-wide (Optional)

```bash
# Install the binary
sudo cp target/release/netflow /usr/local/bin/

# Verify installation
netflow --version
```

## Setting Permissions

NetFlow requires raw socket access to capture packets. You have two options:

### Option 1: Run with sudo (Simple but less secure)

```bash
sudo netflow
```

### Option 2: Set Capabilities (Recommended)

This allows running without sudo:

```bash
sudo setcap cap_net_raw+ep /usr/local/bin/netflow
# or if running from target directory:
sudo setcap cap_net_raw+ep ./target/release/netflow
```

Now you can run without sudo:
```bash
netflow
```

To verify capabilities:
```bash
getcap /usr/local/bin/netflow
```

## Quick Start

### 1. List Network Interfaces

```bash
netflow list
```

### 2. Start Monitoring

```bash
# Auto-detect interface
netflow

# Specify interface
netflow -i eth0

# With verbose logging
netflow -v
```

### 3. Using the TUI

Once running:
- Press `1` for Process view
- Press `2` for Connection view
- Press `h` for Help
- Press `q` to Quit

## Troubleshooting

### Build Errors

**Problem**: Missing libpcap
```
error: could not find native library 'pcap'
```

**Solution**: Install libpcap-dev:
```bash
# Ubuntu/Debian
sudo apt install libpcap-dev

# Fedora
sudo dnf install libpcap-devel
```

**Problem**: Cargo/Rust not found
```
cargo: command not found
```

**Solution**: Install Rust toolchain (see Prerequisites)

### Runtime Errors

**Problem**: Permission denied
```
Error: Permission denied (os error 13)
```

**Solution**: Run with sudo or set capabilities (see Setting Permissions)

**Problem**: Interface not found
```
Error: Interface eth0 not found
```

**Solution**: List available interfaces with `netflow list`

**Problem**: No packets captured

**Solution**:
1. Check interface is up: `ip link show`
2. Verify interface name: `netflow list`
3. Check firewall rules: `sudo iptables -L`
4. Try with sudo: `sudo netflow -i eth0 -v`

## Uninstallation

```bash
# Remove binary
sudo rm /usr/local/bin/netflow

# Remove source directory
cd ..
rm -rf Real-Time-Network-Analyzer
```

## Development Setup

For development work:

```bash
# Install Rust fmt and clippy
rustup component add rustfmt clippy

# Format code
cargo fmt

# Lint code
cargo clippy

# Run tests
cargo test

# Build with verbose output
cargo build --verbose
```

## Docker (Optional)

To run in a container with necessary capabilities:

```bash
docker build -t netflow .
docker run --rm -it --cap-add=NET_RAW --net=host netflow
```

## Security Considerations

- NetFlow requires `CAP_NET_RAW` capability to capture packets
- This is a sensitive permission - use responsibly
- Do not run untrusted code with these permissions
- Consider using network namespaces for isolation
- Review and audit the code before granting capabilities

## Support

For issues and questions:
- GitHub Issues: https://github.com/Sherin-SEF-AI/Real-Time-Network-Analyzer/issues
- Documentation: See README.md
- Check existing issues before creating new ones
