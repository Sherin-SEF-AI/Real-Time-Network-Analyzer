# Contributing to NetFlow

Thank you for considering contributing to NetFlow! This document provides guidelines and instructions for contributing.

## Code of Conduct

- Be respectful and inclusive
- Welcome newcomers and help them get started
- Focus on constructive feedback
- Respect different viewpoints and experiences

## How to Contribute

### Reporting Bugs

Before creating a bug report:
1. Check existing issues to avoid duplicates
2. Use the latest version to see if it's already fixed
3. Collect relevant information (OS, version, logs)

**Good Bug Report Includes:**
- Clear, descriptive title
- Steps to reproduce
- Expected vs actual behavior
- System information (OS, kernel version, Rust version)
- Debug logs (`netflow -d`)
- Sample data if relevant

**Example:**
```
Title: Process names show as "Unknown" for short-lived connections

Environment:
- OS: Ubuntu 22.04
- Kernel: 5.15.0
- NetFlow: v0.1.0

Steps to reproduce:
1. Run `sudo netflow`
2. Execute `curl https://example.com`
3. Observe connection in Connections tab

Expected: Process name shows as "curl"
Actual: Process name shows as "Unknown"

Debug log: [attach log]
```

### Suggesting Features

Feature requests are welcome! Please:
1. Check if it's already suggested
2. Explain the use case
3. Describe the proposed solution
4. Consider implementation complexity

**Good Feature Request:**
```
Title: Add DNS reverse lookup for remote IPs

Use case:
When monitoring connections, IP addresses are hard to interpret.
Reverse DNS would show hostnames (e.g., "google.com" instead of "142.250.80.46")

Proposed solution:
- Add async DNS lookup in background
- Cache results to avoid repeated queries
- Show hostname in Connections tab
- Add --no-dns flag to disable

Implementation notes:
- Use tokio::net::lookup_host()
- Add timeout (2 seconds)
- Handle failures gracefully
```

### Pull Requests

1. **Fork and Clone**
   ```bash
   git clone https://github.com/YOUR_USERNAME/Real-Time-Network-Analyzer.git
   cd Real-Time-Network-Analyzer
   ```

2. **Create a Branch**
   ```bash
   git checkout -b feature/your-feature-name
   # or
   git checkout -b fix/your-bug-fix
   ```

3. **Make Changes**
   - Follow coding standards (see below)
   - Add tests for new functionality
   - Update documentation

4. **Test**
   ```bash
   # Format code
   cargo fmt

   # Run linter
   cargo clippy

   # Run tests
   cargo test

   # Build
   cargo build --release

   # Test manually
   sudo ./target/release/netflow
   ```

5. **Commit**
   ```bash
   git add .
   git commit -m "Add feature: descriptive message"
   ```

   **Commit Message Guidelines:**
   - Use present tense ("Add feature" not "Added feature")
   - Use imperative mood ("Move cursor" not "Moves cursor")
   - Limit first line to 72 characters
   - Reference issues: "Fix #123"

   **Examples:**
   ```
   Add DNS reverse lookup feature

   Implement async DNS resolution for remote IPs in connections view.
   Results are cached for 1 hour to reduce lookup overhead.

   Fixes #42
   ```

6. **Push and Create PR**
   ```bash
   git push origin feature/your-feature-name
   ```
   Then create PR on GitHub.

## Development Setup

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install development dependencies (Ubuntu/Debian)
sudo apt-get install libpcap-dev pkg-config

# Install tools
rustup component add rustfmt clippy
```

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Watch mode (requires cargo-watch)
cargo install cargo-watch
cargo watch -x build
```

### Running Tests

```bash
# All tests
cargo test

# Specific module
cargo test aggregator

# With output
cargo test -- --nocapture

# Integration tests only
cargo test --test '*'
```

### Code Style

We use `rustfmt` and `clippy`:

```bash
# Format all code
cargo fmt

# Check formatting without changing
cargo fmt -- --check

# Run clippy
cargo clippy -- -D warnings
```

**Style Guidelines:**
- Use 4 spaces for indentation
- Maximum line length: 100 characters
- Use meaningful variable names
- Add comments for complex logic
- Document public APIs

**Example:**
```rust
/// Calculate bandwidth over a time window
///
/// # Arguments
/// * `bytes` - Total bytes transferred
/// * `window_secs` - Time window in seconds
///
/// # Returns
/// Bandwidth in bytes per second
pub fn calculate_bandwidth(bytes: u64, window_secs: u64) -> u64 {
    if window_secs == 0 {
        return 0;
    }
    bytes / window_secs
}
```

## Project Structure

```
netflow/
├── src/
│   ├── capture/       # Packet capture (add new capture methods here)
│   ├── parser/        # Protocol parsers (add new protocols here)
│   ├── process/       # Process resolution (OS-specific code)
│   ├── aggregator/    # Statistics and state management
│   ├── ui/            # Terminal UI (add new views here)
│   ├── filter/        # Filtering logic
│   ├── export/        # Export formats (add new formats here)
│   └── main.rs        # Application entry point
├── tests/             # Integration tests
├── docs/              # Documentation
└── config/            # Configuration examples
```

## Adding Features

### Adding a New Protocol

1. Edit `src/parser/mod.rs`
2. Add protocol enum variant
3. Implement parser function
4. Add tests

**Example:**
```rust
// In Protocol enum
pub enum Protocol {
    TCP,
    UDP,
    ICMP,
    SCTP,  // New protocol
    Other(u8),
}

// Add parser
fn parse_sctp_ports(data: &[u8]) -> (Option<u16>, Option<u16>) {
    // Implementation
}

// Add test
#[test]
fn test_sctp_parsing() {
    // Test implementation
}
```

### Adding a New Export Format

1. Edit `src/export/mod.rs`
2. Implement export function
3. Update CLI to accept new format
4. Add documentation

**Example:**
```rust
pub fn export_xml(data: &ExportData, output_path: &str) -> Result<()> {
    // XML export implementation
}
```

### Adding a New UI View

1. Edit `src/ui/mod.rs`
2. Add tab enum variant
3. Implement render function
4. Add keyboard navigation

## Testing

### Unit Tests

Add tests in the same file:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_key() {
        let packet = PacketInfo { /* ... */ };
        let key = packet.connection_key();
        assert!(key.contains("192.168.1.1"));
    }
}
```

### Integration Tests

Create files in `tests/` directory:

```rust
// tests/capture_test.rs
#[test]
fn test_packet_capture() {
    // Integration test
}
```

### Manual Testing Checklist

Before submitting PR:
- [ ] Builds without warnings
- [ ] All tests pass
- [ ] Manually tested on Linux
- [ ] UI displays correctly
- [ ] No memory leaks (run with valgrind)
- [ ] Performance acceptable (profile with perf)
- [ ] Documentation updated

## Documentation

### Code Documentation

Use rustdoc comments:

```rust
/// Brief description
///
/// Longer description with details
///
/// # Examples
/// ```
/// let result = function(arg);
/// assert_eq!(result, expected);
/// ```
///
/// # Panics
/// Panics if condition is met
///
/// # Errors
/// Returns error if condition occurs
pub fn function(arg: Type) -> Result<ReturnType> {
    // Implementation
}
```

### User Documentation

Update relevant files in `docs/`:
- `USAGE.md` - Usage instructions
- `EXAMPLES.md` - Real-world examples
- `INSTALLATION.md` - Installation steps
- `README.md` - Overview and quick start

## Performance Guidelines

- Avoid allocations in hot paths
- Use `dashmap` for concurrent access
- Minimize lock contention
- Profile with `cargo flamegraph`
- Benchmark critical code

**Benchmarking:**
```rust
// In benches/benchmark.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_parser(c: &mut Criterion) {
    c.bench_function("parse_packet", |b| {
        b.iter(|| parse_packet(black_box(SAMPLE_DATA)))
    });
}

criterion_group!(benches, benchmark_parser);
criterion_main!(benches);
```

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Create git tag: `git tag v0.2.0`
4. Push tag: `git push origin v0.2.0`
5. Create GitHub release with binaries

## Getting Help

- **Discord**: [Join our community](#)
- **GitHub Issues**: For bugs and features
- **Discussions**: For questions and ideas

## Recognition

Contributors will be:
- Listed in `CONTRIBUTORS.md`
- Mentioned in release notes
- Credited in commit history

Thank you for contributing to NetFlow! 🎉
