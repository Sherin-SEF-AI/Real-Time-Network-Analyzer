# NetFlow Architecture

## Overview

NetFlow is designed as a multi-threaded pipeline for real-time network traffic analysis with process attribution. The architecture follows a producer-consumer pattern with clear separation of concerns.

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        Main Thread                           │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐      │
│  │  CLI Parser  │→ │  Aggregator  │→ │  TUI Event   │      │
│  │   (clap)     │  │  (Arc+Mutex) │  │    Loop      │      │
│  └──────────────┘  └──────────────┘  └──────────────┘      │
└─────────────────────────────────────────────────────────────┘
         ↓                   ↑                    ↑
         ↓                   │                    │
┌────────────────┐  ┌────────────────┐  ┌────────────────┐
│ Capture Thread │→ │ Process Thread │  │ Cleanup Thread │
│   (libpcap)    │  │   (parser)     │  │   (periodic)   │
└────────────────┘  └────────────────┘  └────────────────┘
```

## Component Details

### 1. Packet Capture Layer (`src/capture/`)

**Responsibility**: Raw packet acquisition

**Implementation**:
- Uses libpcap for packet capture
- Runs in dedicated thread to prevent blocking
- Sends raw packet bytes via mpsc channel
- Handles capture errors and timeouts

**Key Structures**:
```rust
pub struct PacketCapture {
    device: Device,
}
```

**Thread Model**: Single producer thread

**Data Flow**: Network Interface → Raw Bytes → Channel

### 2. Protocol Parser (`src/parser/`)

**Responsibility**: Convert raw packets to structured data

**Implementation**:
- Parses Ethernet, IPv4/IPv6, TCP/UDP/ICMP headers
- Extracts 5-tuple connection identifiers
- Determines packet direction (inbound/outbound)
- Stateless parsing for performance

**Key Structures**:
```rust
pub struct PacketParser;
pub struct PacketInfo {
    pub connection: ConnectionKey,
    pub size: usize,
    pub timestamp: SystemTime,
    pub is_outbound: bool,
}
```

**Thread Model**: Runs in process thread (consumer)

**Data Flow**: Raw Bytes → Parsed PacketInfo

### 3. Process Resolver (`src/process/`)

**Responsibility**: Map network connections to processes

**Implementation**:
- Reads `/proc/net/tcp`, `/proc/net/udp` for socket inodes
- Scans `/proc/{pid}/fd/` to find process owning socket
- Implements two-level cache (inode→PID, PID→name)
- Periodic cache refresh to handle process lifecycle

**Key Structures**:
```rust
pub struct ProcessResolver {
    inode_cache: HashMap<u64, u32>,
    process_cache: HashMap<u32, String>,
}
```

**Thread Model**: Called from process thread, periodic refresh from cleanup thread

**Data Flow**: ConnectionKey → Socket Inode → PID → Process Name

**Optimization**:
- Cache hits avoid expensive /proc scans
- Lazy resolution (resolve on first packet)
- Batch cache cleanup

### 4. Traffic Aggregator (`src/aggregator/`)

**Responsibility**: Maintain connection state and calculate statistics

**Implementation**:
- Tracks all active connections in HashMap
- Accumulates byte/packet counts per connection
- Calculates bandwidth over sliding time windows
- Groups connections by process for reporting
- Removes stale connections based on timeout

**Key Structures**:
```rust
pub struct TrafficAggregator {
    connections: HashMap<ConnectionKey, Connection>,
    resolver: ProcessResolver,
    bandwidth_window: Duration,
    // ...
}

pub struct Connection {
    pub key: ConnectionKey,
    pub pid: Option<u32>,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    // ...
}
```

**Thread Model**: Shared via `Arc<Mutex<TrafficAggregator>>`

**Data Flow**: PacketInfo → Connection State Update → Statistics

**Bandwidth Calculation**:
```
bandwidth = total_bytes_in_window / window_duration_seconds
```

### 5. Terminal UI (`src/ui/`)

**Responsibility**: Interactive visualization

**Implementation**:
- Built with ratatui + crossterm
- Multiple views (Process, Connection, Help)
- Real-time updates via main loop
- Keyboard-driven navigation
- Lock aggregator briefly for rendering

**Key Structures**:
```rust
pub struct App {
    pub should_quit: bool,
    pub view_mode: ViewMode,
    pub scroll_offset: usize,
}

pub enum ViewMode {
    ProcessView,
    ConnectionView,
    HelpView,
}
```

**Thread Model**: Runs in main thread

**Update Frequency**: ~10 FPS (100ms poll interval)

**Data Flow**: Aggregator (read lock) → Render → Terminal

### 6. Filter Engine (`src/filter/`)

**Responsibility**: Connection filtering

**Implementation**:
- Supports filtering by PID, process name, protocol, port, IP
- Regex support for process names
- Bandwidth threshold filtering
- Applied at query time (not capture time)

**Key Structures**:
```rust
pub struct ConnectionFilter {
    pub process_name: Option<Regex>,
    pub pid: Option<u32>,
    pub protocol: Option<Protocol>,
    // ...
}
```

**Thread Model**: Used by UI rendering

### 7. Export Module (`src/export/`)

**Responsibility**: Data persistence

**Implementation**:
- JSON export (structured, machine-readable)
- CSV export (spreadsheet-friendly)
- Human-readable byte formatting
- Export on application exit or on-demand

**Formats**:
- JSON: Full connection/process objects with metadata
- CSV: Tabular format for analysis tools

## Data Structures

### Core Types (`src/types.rs`)

```rust
// 5-tuple connection identifier
pub struct ConnectionKey {
    pub src_ip: IpAddr,
    pub src_port: u16,
    pub dst_ip: IpAddr,
    pub dst_port: u16,
    pub protocol: Protocol,
}

// Connection state
pub struct Connection {
    pub key: ConnectionKey,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub first_seen: SystemTime,
    pub last_seen: SystemTime,
}

// Process aggregated stats
pub struct ProcessStats {
    pub pid: u32,
    pub name: String,
    pub connections: Vec<ConnectionKey>,
    pub total_bytes_sent: u64,
    pub total_bytes_received: u64,
    pub bandwidth_up: f64,
    pub bandwidth_down: f64,
}
```

## Threading Model

### Threads

1. **Main Thread**: UI event loop, rendering
2. **Capture Thread**: Packet capture (libpcap)
3. **Process Thread**: Packet parsing and aggregation
4. **Cleanup Thread**: Periodic maintenance

### Synchronization

- **Channel**: Capture → Process (mpsc, bounded by capture rate)
- **Mutex**: Shared access to TrafficAggregator
- **Lock Duration**: Minimal (only during updates/queries)

### Concurrency Safety

- Aggregator protected by `Mutex`
- No shared mutable state between threads
- Clean shutdown via channel drops

## Performance Characteristics

### Bottlenecks

1. **Process Resolution**: `/proc` filesystem access
   - Mitigated by caching
   - Lazy resolution

2. **Lock Contention**: Aggregator mutex
   - Short critical sections
   - Read-heavy workload (UI polls)

3. **Packet Rate**: High packet rate can saturate parser
   - Consider packet sampling for very high traffic

### Memory Usage

- Connection table grows with active connections
- Stale connection cleanup prevents unbounded growth
- Cache size proportional to number of processes

### Scalability

- **Packet Rate**: ~10k-100k packets/sec on modern hardware
- **Connections**: Thousands of concurrent connections
- **Processes**: Hundreds of processes tracked

## Error Handling

### Strategy

- Use `anyhow::Result` for propagating errors
- Log errors with context
- Graceful degradation (missing process info → "Unknown")
- Non-fatal errors don't crash application

### Error Categories

1. **Permission Errors**: CAP_NET_RAW required
2. **Parse Errors**: Malformed packets → logged & skipped
3. **Process Errors**: Process exit → cached entry removed
4. **UI Errors**: Terminal issues → clean shutdown

## Future Improvements

### Performance

- [ ] Packet sampling for high-traffic scenarios
- [ ] Lock-free data structures for aggregator
- [ ] Batch processing of packets
- [ ] SIMD optimizations for parsing

### Features

- [ ] Historical data storage (time-series DB)
- [ ] GeoIP lookup for external IPs
- [ ] Protocol-specific parsing (HTTP, DNS, etc.)
- [ ] Alert system (anomaly detection)
- [ ] Web dashboard (in addition to TUI)

### Architecture

- [ ] Plugin system for protocol parsers
- [ ] Distributed mode (multiple hosts)
- [ ] eBPF-based capture (kernel bypass)
- [ ] Configuration file support

## Security Considerations

### Privileges

- Requires `CAP_NET_RAW` capability
- Should not run as full root when possible
- Use `setcap` for minimal privileges

### Data Handling

- Packet payload is not stored (headers only)
- Process information from `/proc` is read-only
- Export files may contain sensitive connection data

### Attack Surface

- Packet parsing: Robust against malformed packets
- `/proc` access: Read-only, standard kernel interface
- UI: No network exposure, local only

## Testing Strategy

### Unit Tests

- Protocol parsing (various packet types)
- Connection key generation
- Bandwidth calculations
- Filter matching

### Integration Tests

- End-to-end packet flow
- Process resolution
- Aggregation correctness

### Manual Tests

- Various network interfaces
- High packet rates
- Process lifecycle (start/stop during capture)
- Long-running stability

## Dependencies

### Core

- `pcap`: Packet capture
- `pnet`: Protocol parsing
- `tokio`: Async runtime (future use)
- `ratatui`: Terminal UI

### System

- libpcap: System library for packet capture
- Linux /proc filesystem: Process information

## Build and Deploy

### Build Artifacts

- Single static binary
- No runtime dependencies (except libpcap.so)
- Cross-compilation supported (Linux targets)

### Deployment

1. Copy binary to target
2. Set capabilities: `setcap cap_net_raw+ep netflow`
3. Run: `./netflow`

---

*Document Version: 1.0*
*Last Updated: 2024*
