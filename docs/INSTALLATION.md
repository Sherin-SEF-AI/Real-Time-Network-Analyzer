# Installation Guide

## Prerequisites

### System Requirements

- **Operating System**: Linux (kernel 2.6 or later)
- **Architecture**: x86_64, ARM64, or other Rust-supported architectures
- **RAM**: Minimum 512MB, recommended 1GB+
- **Disk Space**: ~500MB for build dependencies and compiled binary

### Required Software

1. **Rust Toolchain** (1.70 or later)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Build Dependencies**

   **Ubuntu/Debian:**
   ```bash
   sudo apt-get update
   sudo apt-get install -y \
       build-essential \
       pkg-config \
       libpcap-dev \
       git
   ```

   **Fedora/RHEL/CentOS:**
   ```bash
   sudo dnf install -y \
       gcc \
       gcc-c++ \
       pkg-config \
       libpcap-devel \
       git
   ```

   **Arch Linux:**
   ```bash
   sudo pacman -S --needed \
       base-devel \
       pkg-config \
       libpcap \
       git
   ```

   **Alpine Linux:**
   ```bash
   apk add --no-cache \
       build-base \
       pkgconfig \
       libpcap-dev \
       git
   ```

## Building from Source

### Option 1: Standard Build

1. **Clone the repository:**
   ```bash
   git clone https://github.com/Sherin-SEF-AI/Real-Time-Network-Analyzer.git
   cd Real-Time-Network-Analyzer
   ```

2. **Build the project:**
   ```bash
   # Development build (faster compilation, slower runtime)
   cargo build

   # Production build (optimized)
   cargo build --release
   ```

3. **The binary will be located at:**
   - Debug: `target/debug/netflow`
   - Release: `target/release/netflow`

### Option 2: Using the Build Script

```bash
chmod +x build.sh
./build.sh
```

### Option 3: Direct Installation

```bash
cargo install --path .
```

This will install `netflow` to `~/.cargo/bin/netflow`

## Post-Installation Setup

### Option A: System-wide Installation (Requires Root)

```bash
sudo cp target/release/netflow /usr/local/bin/
sudo chmod +x /usr/local/bin/netflow
```

### Option B: Set Linux Capabilities (Recommended)

This allows running without sudo:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip target/release/netflow
```

Or for system-wide installation:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip /usr/local/bin/netflow
```

**Verify capabilities:**
```bash
getcap /usr/local/bin/netflow
```

Should output:
```
/usr/local/bin/netflow = cap_net_admin,cap_net_raw+eip
```

### Option C: Using sudo (Simple but less secure)

Simply run with sudo:
```bash
sudo ./target/release/netflow
```

## Verification

Test the installation:

```bash
# With capabilities set
netflow --help

# OR with sudo
sudo netflow --help
```

Expected output:
```
NetFlow - Real-time Network Traffic Analyzer

Usage: netflow [OPTIONS]

Options:
  -i, --interface <INTERFACE>  Network interface to monitor
  -p, --promiscuous           Enable promiscuous mode
  -f, --filter <FILTER>       BPF filter expression
  ...
```

## Build Troubleshooting

### Error: "failed to run custom build command for `pcap-sys`"

**Cause**: libpcap development headers not installed

**Solution**:
```bash
# Ubuntu/Debian
sudo apt-get install libpcap-dev

# Fedora/RHEL
sudo dnf install libpcap-devel
```

### Error: "linker `cc` not found"

**Cause**: C compiler not installed

**Solution**:
```bash
# Ubuntu/Debian
sudo apt-get install build-essential

# Fedora/RHEL
sudo dnf install gcc
```

### Error: "failed to get ... as a dependency"

**Cause**: Network connectivity issues or crates.io unavailable

**Solution**:
1. Check internet connection
2. Try using a different network
3. Configure a mirror if behind corporate firewall

### Error: "cargo: command not found"

**Cause**: Rust not installed or not in PATH

**Solution**:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Slow Compilation

**Solutions**:
1. Use cargo's `-j` flag to limit parallel jobs:
   ```bash
   cargo build --release -j 2
   ```

2. Use `sccache` to cache compilations:
   ```bash
   cargo install sccache
   export RUSTC_WRAPPER=sccache
   cargo build --release
   ```

## Performance Optimization

### Optimized Release Build

For maximum performance:

```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

### Link-Time Optimization

Already enabled in `Cargo.toml`:
```toml
[profile.release]
lto = true
codegen-units = 1
```

## Cross-Compilation

To build for a different architecture:

```bash
# Install cross-compilation tool
cargo install cross

# Build for ARM64
cross build --release --target aarch64-unknown-linux-gnu

# Build for ARMv7
cross build --release --target armv7-unknown-linux-gnueabihf
```

## Uninstallation

### Remove Binary

```bash
# If installed system-wide
sudo rm /usr/local/bin/netflow

# If installed via cargo
cargo uninstall netflow
```

### Remove Source

```bash
cd ..
rm -rf Real-Time-Network-Analyzer
```

## Development Setup

For contributors:

```bash
# Install development tools
rustup component add rustfmt clippy

# Format code
cargo fmt

# Run linter
cargo clippy

# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run -- -d
```

## Container Build (Optional)

Build as a Docker container:

```bash
docker build -t netflow .
docker run --rm --cap-add=NET_RAW --cap-add=NET_ADMIN --net=host netflow
```

## Next Steps

- Read [USAGE.md](USAGE.md) for usage instructions
- Check [EXAMPLES.md](EXAMPLES.md) for common use cases
- Review [FAQ.md](FAQ.md) for common questions
