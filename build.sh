#!/bin/bash

# NetFlow Build Script
# This script automates the build and installation process

set -e  # Exit on error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Functions
log_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

log_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

check_dependency() {
    if ! command -v "$1" &> /dev/null; then
        log_error "$1 is not installed"
        return 1
    else
        log_info "$1 found: $(command -v $1)"
        return 0
    fi
}

# Banner
echo "=================================="
echo "  NetFlow Build Script"
echo "=================================="
echo ""

# Check for Rust
log_info "Checking dependencies..."
if ! check_dependency "cargo"; then
    log_error "Rust is not installed. Please install from https://rustup.rs/"
    exit 1
fi

# Check for libpcap
if ! pkg-config --exists libpcap 2>/dev/null; then
    log_warn "libpcap-dev not found via pkg-config"
    log_info "Attempting to continue anyway..."
fi

# Check Rust version
RUST_VERSION=$(rustc --version | awk '{print $2}')
log_info "Rust version: $RUST_VERSION"

# Build type
BUILD_TYPE="${1:-release}"

if [ "$BUILD_TYPE" = "debug" ]; then
    log_info "Building in DEBUG mode..."
    cargo build
    BINARY_PATH="target/debug/netflow"
elif [ "$BUILD_TYPE" = "release" ]; then
    log_info "Building in RELEASE mode (optimized)..."
    cargo build --release
    BINARY_PATH="target/release/netflow"
else
    log_error "Invalid build type: $BUILD_TYPE"
    log_info "Usage: $0 [release|debug]"
    exit 1
fi

# Check if build succeeded
if [ ! -f "$BINARY_PATH" ]; then
    log_error "Build failed - binary not found at $BINARY_PATH"
    exit 1
fi

log_info "Build successful!"
log_info "Binary location: $BINARY_PATH"

# Get binary size
BINARY_SIZE=$(du -h "$BINARY_PATH" | cut -f1)
log_info "Binary size: $BINARY_SIZE"

# Offer installation
echo ""
echo "=================================="
echo "  Installation Options"
echo "=================================="
echo ""
echo "1. Run locally:              ./$BINARY_PATH"
echo "2. Install system-wide:      sudo cp $BINARY_PATH /usr/local/bin/"
echo "3. Set capabilities:         sudo setcap cap_net_raw,cap_net_admin=eip $BINARY_PATH"
echo "4. Install to ~/.cargo/bin:  cargo install --path ."
echo ""

read -p "Would you like to install system-wide? (y/N) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    log_info "Installing to /usr/local/bin/netflow..."
    sudo cp "$BINARY_PATH" /usr/local/bin/netflow
    sudo chmod +x /usr/local/bin/netflow

    read -p "Set capabilities to run without sudo? (y/N) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        log_info "Setting capabilities..."
        sudo setcap cap_net_raw,cap_net_admin=eip /usr/local/bin/netflow
        log_info "Capabilities set. You can now run 'netflow' without sudo"

        # Verify
        CAPS=$(getcap /usr/local/bin/netflow)
        log_info "Capabilities: $CAPS"
    else
        log_warn "You will need to run netflow with sudo"
    fi

    log_info "Installation complete!"
    log_info "Run with: netflow --help"
else
    log_info "No installation performed"
    log_info "Run with: sudo ./$BINARY_PATH"
fi

echo ""
log_info "Build complete! Check README.md for usage instructions."
