# Contributing to NetFlow

Thank you for your interest in contributing to NetFlow! This document provides guidelines and instructions for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Making Changes](#making-changes)
- [Testing](#testing)
- [Submitting Changes](#submitting-changes)
- [Coding Standards](#coding-standards)
- [Project Structure](#project-structure)

## Code of Conduct

- Be respectful and inclusive
- Welcome newcomers and help them learn
- Focus on constructive feedback
- Report unacceptable behavior to project maintainers

## Getting Started

1. Fork the repository on GitHub
2. Clone your fork locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/Real-Time-Network-Analyzer.git
   cd Real-Time-Network-Analyzer
   ```
3. Add the upstream repository:
   ```bash
   git remote add upstream https://github.com/Sherin-SEF-AI/Real-Time-Network-Analyzer.git
   ```
4. Create a branch for your changes:
   ```bash
   git checkout -b feature/your-feature-name
   ```

## Development Setup

### Prerequisites

- Rust 1.70 or later
- libpcap development libraries
- Linux operating system

### Setup

```bash
# Install dependencies
sudo apt install libpcap-dev  # Ubuntu/Debian
# or
sudo dnf install libpcap-devel  # Fedora

# Build the project
cargo build

# Run tests
cargo test

# Run with verbose logging
sudo cargo run -- -v
```

## Making Changes

### Before You Start

- Check existing issues and PRs to avoid duplicate work
- For major changes, open an issue first to discuss
- Keep changes focused on a single feature or bug fix

### Development Workflow

1. **Keep your fork updated**:
   ```bash
   git fetch upstream
   git merge upstream/main
   ```

2. **Make your changes**:
   - Write clear, concise code
   - Follow Rust best practices
   - Add comments for complex logic
   - Update documentation as needed

3. **Format your code**:
   ```bash
   cargo fmt
   ```

4. **Lint your code**:
   ```bash
   cargo clippy -- -D warnings
   ```

5. **Test your changes**:
   ```bash
   cargo test
   cargo build --release
   ```

## Testing

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run tests with output
cargo test -- --nocapture

# Run integration tests
cargo test --test '*'
```

### Writing Tests

- Add unit tests in the same file as the code
- Add integration tests in `tests/` directory
- Use descriptive test names
- Test edge cases and error conditions

Example:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_key_creation() {
        let key = ConnectionKey {
            src_ip: "192.168.1.1".parse().unwrap(),
            src_port: 8080,
            dst_ip: "192.168.1.2".parse().unwrap(),
            dst_port: 443,
            protocol: Protocol::TCP,
        };

        assert_eq!(key.protocol, Protocol::TCP);
    }
}
```

## Submitting Changes

### Commit Messages

Follow conventional commit format:

```
type(scope): brief description

Longer description if needed

Fixes #issue_number
```

Types:
- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

Examples:
```
feat(capture): add support for IPv6 packets
fix(ui): correct bandwidth calculation in process view
docs(readme): update installation instructions
```

### Pull Request Process

1. **Update documentation**:
   - Update README.md if needed
   - Add docstrings to new functions
   - Update CHANGELOG.md

2. **Create pull request**:
   - Use a clear, descriptive title
   - Reference related issues
   - Describe what changed and why
   - Include screenshots for UI changes

3. **PR template**:
   ```markdown
   ## Description
   Brief description of changes

   ## Type of Change
   - [ ] Bug fix
   - [ ] New feature
   - [ ] Breaking change
   - [ ] Documentation update

   ## Testing
   Describe how you tested your changes

   ## Checklist
   - [ ] Code follows project style guidelines
   - [ ] Self-review completed
   - [ ] Comments added for complex code
   - [ ] Documentation updated
   - [ ] No new warnings
   - [ ] Tests added/updated
   - [ ] All tests pass
   ```

4. **Review process**:
   - Address reviewer feedback promptly
   - Make requested changes
   - Ask questions if unclear
   - Be open to suggestions

## Coding Standards

### Rust Style Guide

- Follow [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Prefer explicit types when it improves clarity
- Use meaningful variable names

### Best Practices

1. **Error Handling**:
   ```rust
   // Use anyhow::Result for functions that can fail
   fn parse_packet(data: &[u8]) -> Result<PacketInfo> {
       let packet = parse(data).context("Failed to parse packet")?;
       Ok(packet)
   }
   ```

2. **Logging**:
   ```rust
   log::info!("Starting packet capture on {}", interface);
   log::debug!("Parsed packet: {:?}", packet);
   log::error!("Failed to resolve process: {}", error);
   ```

3. **Documentation**:
   ```rust
   /// Parse a raw packet and extract connection information
   ///
   /// # Arguments
   /// * `data` - Raw packet bytes
   ///
   /// # Returns
   /// * `Ok(PacketInfo)` - Successfully parsed packet
   /// * `Err` - Parse error with context
   pub fn parse(&self, data: &[u8]) -> Result<PacketInfo> {
       // ...
   }
   ```

4. **Concurrency**:
   - Use channels for thread communication
   - Prefer `Arc<Mutex<T>>` for shared state
   - Document thread safety guarantees

## Project Structure

```
src/
├── capture/      # Packet capture (libpcap interface)
├── parser/       # Protocol parsing (TCP/UDP/ICMP)
├── process/      # Process resolution (/proc mapping)
├── aggregator/   # Traffic statistics and aggregation
├── ui/           # Terminal UI (ratatui)
├── filter/       # Connection filtering
├── export/       # Data export (JSON/CSV)
├── types.rs      # Core data structures
└── main.rs       # Application entry point
```

### Adding New Features

1. **New module**: Create in appropriate directory
2. **Update main.rs**: Add module declaration
3. **Add tests**: Create test file or add tests inline
4. **Update docs**: Add to README.md and inline docs

## Areas for Contribution

### Beginner-Friendly

- Documentation improvements
- Adding tests
- Fixing typos
- Improving error messages
- Adding examples

### Intermediate

- Performance optimizations
- New filtering options
- Export format improvements
- UI enhancements
- Bug fixes

### Advanced

- GeoIP integration
- Historical analysis mode
- Alert system
- Web dashboard
- Docker support
- Advanced protocol support

## Getting Help

- Open an issue for questions
- Check existing documentation
- Review similar projects
- Ask in pull request discussions

## Recognition

Contributors will be:
- Listed in CONTRIBUTORS.md
- Mentioned in release notes
- Acknowledged in the project

Thank you for contributing to NetFlow! 🎉
