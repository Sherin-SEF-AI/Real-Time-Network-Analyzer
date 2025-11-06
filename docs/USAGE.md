# Usage Guide

This guide covers the detailed usage of NetFlow.

## Quick Start

```bash
# Basic usage (requires root)
sudo netflow

# Monitor specific interface
sudo netflow -i eth0

# With BPF filter
sudo netflow -f "tcp port 443"
```

## Command-Line Interface

### Synopsis

```
netflow [OPTIONS]
```

### Options

| Option | Long Form | Description | Default |
|--------|-----------|-------------|---------|
| `-i` | `--interface <NAME>` | Network interface to monitor | Auto-detect |
| `-p` | `--promiscuous` | Enable promiscuous mode | false |
| `-f` | `--filter <EXPR>` | BPF filter expression | None |
| `-e` | `--export <FILE>` | Export to JSON/CSV file | None |
| `-r` | `--refresh <MS>` | Refresh interval (milliseconds) | 1000 |
| `-d` | `--debug` | Enable debug logging | false |
| `-h` | `--help` | Show help message | - |
| `-V` | `--version` | Show version | - |

## Interface Selection

### Auto-detection

By default, NetFlow automatically selects the first available non-loopback interface:

```bash
sudo netflow
```

### Manual Selection

Specify interface explicitly:

```bash
sudo netflow -i eth0
sudo netflow -i wlan0
sudo netflow -i enp0s3
```

### List Available Interfaces

```bash
ip link show
# or
ifconfig -a
# or
ls /sys/class/net/
```

## BPF Filters

Berkeley Packet Filter (BPF) expressions allow filtering traffic before processing.

### Filter Syntax

**By Port:**
```bash
sudo netflow -f "port 80"              # HTTP traffic
sudo netflow -f "port 443"             # HTTPS traffic
sudo netflow -f "port 22"              # SSH traffic
sudo netflow -f "portrange 8000-9000"  # Port range
```

**By Protocol:**
```bash
sudo netflow -f "tcp"                  # TCP only
sudo netflow -f "udp"                  # UDP only
sudo netflow -f "icmp"                 # ICMP only
```

**By Host:**
```bash
sudo netflow -f "host 192.168.1.1"     # Specific host
sudo netflow -f "src host 10.0.0.1"    # Source host
sudo netflow -f "dst host 8.8.8.8"     # Destination host
```

**By Network:**
```bash
sudo netflow -f "net 192.168.1.0/24"   # Entire subnet
sudo netflow -f "src net 10.0.0.0/8"   # Source network
```

**Complex Filters:**
```bash
# HTTPS traffic only
sudo netflow -f "tcp port 443"

# Exclude SSH
sudo netflow -f "not port 22"

# HTTP or HTTPS
sudo netflow -f "tcp port 80 or tcp port 443"

# Specific host on specific port
sudo netflow -f "host 192.168.1.100 and port 80"

# Exclude local network
sudo netflow -f "not net 192.168.0.0/16"
```

## User Interface

NetFlow has a tabbed interface with three main views:

### Overview Tab

Shows system-wide statistics:
- Total upload/download bandwidth
- Active connection count
- Total packet count
- System uptime

**Navigation:**
- `Tab` / `Shift+Tab`: Switch between tabs
- `q`: Quit

### Processes Tab

Lists all processes with network activity:

**Columns:**
- PID: Process ID
- Process: Process name
- Upload: Current upload speed
- Download: Current download speed
- Conns: Number of active connections
- Total: Total bytes transferred

**Sorting:**
- `b`: Sort by bandwidth (default)
- `n`: Sort by name
- `c`: Sort by connection count

**Navigation:**
- `↑` / `↓`: Scroll through processes
- `Tab`: Next tab
- `q`: Quit

### Connections Tab

Shows all active network connections:

**Columns:**
- Source: Source IP:Port
- Destination: Destination IP:Port
- Protocol: TCP/UDP/ICMP
- Process: Associated process
- Sent: Bytes sent
- Received: Bytes received

**Navigation:**
- `↑` / `↓`: Scroll through connections
- `Tab`: Next tab
- `q`: Quit

## Data Export

### JSON Export

Export complete snapshot in JSON format:

```bash
sudo netflow -e /tmp/traffic.json
```

**Output Structure:**
```json
{
  "timestamp": "2024-01-01T12:00:00Z",
  "total_bandwidth_sent": 1024000,
  "total_bandwidth_received": 2048000,
  "total_packets": 50000,
  "connection_count": 42,
  "uptime_seconds": 300,
  "processes": [
    {
      "pid": 1234,
      "name": "firefox",
      "cmdline": "/usr/bin/firefox",
      "total_bytes_sent": 500000,
      "total_bytes_received": 1000000,
      "connection_count": 15
    }
  ],
  "connections": [
    {
      "src_addr": "192.168.1.100",
      "dst_addr": "93.184.216.34",
      "src_port": 54321,
      "dst_port": 443,
      "protocol": "TCP",
      "bytes_sent": 5000,
      "bytes_received": 50000,
      "process_name": "firefox",
      "process_pid": 1234
    }
  ]
}
```

### CSV Export

Export connections in CSV format:

```bash
sudo netflow -e /tmp/traffic.csv
```

**Output Format:**
```csv
timestamp,src_addr,dst_addr,src_port,dst_port,protocol,bytes_sent,bytes_received,packets_sent,packets_received,process_name,process_pid
2024-01-01T12:00:00Z,192.168.1.100,93.184.216.34,54321,443,TCP,5000,50000,100,200,firefox,1234
```

### Automated Export

For continuous monitoring with periodic snapshots:

```bash
# Export every 5 minutes using cron
*/5 * * * * sudo netflow -e /var/log/netflow/$(date +\%Y\%m\%d_\%H\%M).json
```

## Performance Tuning

### Refresh Interval

Adjust UI refresh rate to reduce CPU usage:

```bash
# Slower refresh (500ms = 2 FPS)
sudo netflow -r 500

# Faster refresh (250ms = 4 FPS)
sudo netflow -r 250

# Very slow (5000ms = 0.2 FPS)
sudo netflow -r 5000
```

### Promiscuous Mode

Capture all packets on network segment (requires appropriate network setup):

```bash
sudo netflow -p
```

**Note**: Only useful when connected to hub or mirror port on switch.

## Logging

### Enable Debug Logging

```bash
sudo netflow -d
```

Logs are written to stderr. Redirect to file:

```bash
sudo netflow -d 2> /tmp/netflow.log
```

### Using RUST_LOG

For more granular control:

```bash
RUST_LOG=trace sudo -E netflow
RUST_LOG=debug sudo -E netflow
RUST_LOG=info sudo -E netflow
```

## Common Workflows

### Monitor Web Traffic

```bash
sudo netflow -f "tcp port 80 or tcp port 443"
```

### Find Bandwidth Hogs

```bash
# Run netflow, switch to Processes tab, sort by bandwidth (press 'b')
sudo netflow
```

### Investigate Specific Process

```bash
# Find PID first
ps aux | grep process_name

# Then filter by that process in the UI
sudo netflow
```

### Capture for Analysis

```bash
# Export after 5 minutes
timeout 300 sudo netflow -e /tmp/analysis.json

# Then analyze with jq
jq '.processes | sort_by(.total_bytes_sent) | reverse | .[0:10]' /tmp/analysis.json
```

### Monitor During Test

```bash
# Start monitoring
sudo netflow -f "host test-server.example.com"

# In another terminal, run your test
curl https://test-server.example.com/large-file
```

## Permissions

### Running Without sudo

Set capabilities once:

```bash
sudo setcap cap_net_raw,cap_net_admin=eip /usr/local/bin/netflow
```

Then run normally:

```bash
netflow
```

### Verify Capabilities

```bash
getcap /usr/local/bin/netflow
```

Should show:
```
/usr/local/bin/netflow = cap_net_admin,cap_net_raw+eip
```

## Integration Examples

### Log to Database

```bash
#!/bin/bash
while true; do
    sudo netflow -e /tmp/snapshot.json
    python3 import_to_db.py /tmp/snapshot.json
    sleep 300  # 5 minutes
done
```

### Alert on High Usage

```bash
#!/bin/bash
sudo netflow -e /tmp/check.json
TOTAL=$(jq '.total_bandwidth_sent + .total_bandwidth_received' /tmp/check.json)
if [ $TOTAL -gt 1000000000 ]; then  # 1 GB/s
    echo "High bandwidth usage detected!" | mail -s "Alert" admin@example.com
fi
```

### Integration with Grafana

1. Export data periodically
2. Parse JSON with telegraf
3. Store in InfluxDB
4. Visualize with Grafana

## Troubleshooting

### No Processes Shown

**Symptoms**: Connections visible but process column shows "Unknown"

**Solutions**:
- Run with sudo
- Check `/proc` filesystem is mounted
- Verify process hasn't already exited
- Increase process scan frequency

### High CPU Usage

**Solutions**:
- Increase refresh interval: `-r 2000`
- Apply BPF filter to reduce packet count
- Ensure running release build
- Check for packet storm on network

### No Packets Captured

**Solutions**:
- Verify interface name: `ip link show`
- Check interface is up: `ip link set eth0 up`
- Verify no conflicting BPF filter
- Test with tcpdump: `sudo tcpdump -i eth0 -c 10`

## Best Practices

1. **Use BPF filters** to reduce overhead when monitoring specific traffic
2. **Set capabilities** instead of running with sudo for better security
3. **Export periodically** for historical analysis
4. **Monitor bandwidth** during deployments to catch issues early
5. **Combine with other tools** like tcpdump for deep packet inspection

## Next Steps

- Check [EXAMPLES.md](EXAMPLES.md) for real-world scenarios
- Read [FAQ.md](FAQ.md) for common questions
- Review [CONTRIBUTING.md](CONTRIBUTING.md) to improve NetFlow
