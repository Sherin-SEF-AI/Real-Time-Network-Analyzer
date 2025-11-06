# Real-World Examples

This document provides practical examples for common use cases.

## 1. Monitoring a Web Server

### Scenario
You're running a web server and want to monitor which processes are consuming bandwidth.

### Solution
```bash
# Monitor HTTP and HTTPS traffic
sudo netflow -f "tcp port 80 or tcp port 443"
```

### What to Look For
- Nginx/Apache processes in the Process tab
- High upload bandwidth = serving content
- High download bandwidth = receiving requests
- Connection count indicates concurrent users

### Advanced
```bash
# Monitor only incoming web traffic
sudo netflow -f "tcp dst port 80 or tcp dst port 443"

# Export every 10 minutes for analysis
watch -n 600 'sudo netflow -e /var/log/netflow/$(date +%Y%m%d_%H%M).json'
```

## 2. Debugging Application Network Issues

### Scenario
Your application seems slow. You suspect network issues.

### Solution
```bash
# Find the application PID
ps aux | grep myapp

# Monitor all traffic, watch the process in the UI
sudo netflow
```

### Analysis Steps
1. Press `Tab` to go to Processes tab
2. Press `n` to sort by name, find your process
3. Check bandwidth - is it saturated?
4. Press `Tab` to go to Connections tab
5. Look for connections from your process
6. Check for:
   - Connections to unexpected hosts
   - Connections stuck with no traffic
   - Very high latency (many retransmissions)

### Export for Developer
```bash
sudo netflow -e /tmp/app_network.json
# Send to developer
jq '.connections[] | select(.process_name == "myapp")' /tmp/app_network.json
```

## 3. Detecting Unauthorized Network Activity

### Scenario
Security audit - check for unexpected outbound connections.

### Solution
```bash
# Monitor all outbound traffic
sudo netflow -f "tcp[tcpflags] & tcp-syn != 0"
```

### Red Flags
- Unknown processes making connections
- Connections to unusual ports (not 80, 443, 22)
- Connections to foreign countries (if you're local-only)
- Processes running as root making connections
- High bandwidth from system processes

### Investigation
```bash
# Export for forensics
sudo netflow -e /tmp/security_audit.json

# Check for connections to specific country (requires GeoIP)
jq '.connections[] | select(.dst_country == "CN")' /tmp/security_audit.json

# Find all unique remote IPs
jq -r '.connections[].dst_addr' /tmp/security_audit.json | sort -u
```

## 4. Bandwidth Quota Monitoring

### Scenario
You have a monthly bandwidth cap and need to track usage per application.

### Solution
```bash
# Create a monitoring script
cat > monitor_quota.sh << 'EOF'
#!/bin/bash

QUOTA_GB=100
DATA_FILE="/var/lib/netflow/usage.json"

# Capture current snapshot
sudo netflow -e /tmp/current.json

# Aggregate with previous data
python3 << 'PYTHON'
import json
from pathlib import Path

current = json.load(open("/tmp/current.json"))
total = current["total_bandwidth_sent"] + current["total_bandwidth_received"]

data_file = Path("/var/lib/netflow/usage.json")
if data_file.exists():
    history = json.load(data_file.open())
else:
    history = {"total_bytes": 0, "processes": {}}

history["total_bytes"] += total

for proc in current["processes"]:
    pid = proc["pid"]
    name = proc["name"]
    key = f"{pid}:{name}"

    if key not in history["processes"]:
        history["processes"][key] = 0

    history["processes"][key] += proc["total_bytes_sent"] + proc["total_bytes_received"]

json.dump(history, data_file.open("w"), indent=2)

# Report
total_gb = history["total_bytes"] / (1024**3)
print(f"Total bandwidth used: {total_gb:.2f} GB / {QUOTA_GB} GB")

if total_gb > QUOTA_GB * 0.8:
    print("WARNING: Approaching bandwidth quota!")
PYTHON
EOF

chmod +x monitor_quota.sh

# Run hourly
(crontab -l 2>/dev/null; echo "0 * * * * /path/to/monitor_quota.sh") | crontab -
```

## 5. Docker Container Monitoring

### Scenario
Monitor bandwidth usage of Docker containers.

### Solution
```bash
# Monitor Docker bridge network
sudo netflow -i docker0

# Or monitor specific container
docker inspect CONTAINER_ID | grep -i ipaddress
sudo netflow -f "host CONTAINER_IP"
```

### Per-Container Bandwidth
```bash
# Get all container IPs
docker ps -q | xargs docker inspect -f '{{.Name}} {{.NetworkSettings.IPAddress}}'

# Monitor and tag by container
sudo netflow -e /tmp/docker_traffic.json

# Analyze per container
jq -r '.connections[] | "\(.src_addr) \(.dst_addr) \(.bytes_sent + .bytes_received)"' /tmp/docker_traffic.json | \
while read src dst bytes; do
    container=$(docker ps --format '{{.Names}}' --filter "network=bridge" | while read name; do
        ip=$(docker inspect -f '{{.NetworkSettings.IPAddress}}' $name)
        if [ "$ip" = "$src" ] || [ "$ip" = "$dst" ]; then
            echo $name
            break
        fi
    done)
    echo "$container $bytes bytes"
done | sort -k2 -n
```

## 6. Troubleshooting Slow Download

### Scenario
File downloads are slow. Is it your connection or the server?

### Solution
```bash
# Start monitoring before download
sudo netflow &
NETFLOW_PID=$!

# Start download
wget https://example.com/large-file.zip

# After download completes, check netflow
# Look for wget process in Process tab

# Stop netflow
kill $NETFLOW_PID

# Export and analyze
sudo netflow -e /tmp/download_analysis.json
```

### Analysis
```python
import json

data = json.load(open("/tmp/download_analysis.json"))

# Find wget connections
wget_conns = [c for c in data["connections"] if c.get("process_name") == "wget"]

for conn in wget_conns:
    download_speed = conn["bytes_received"] / data["uptime_seconds"]
    print(f"Download from {conn['dst_addr']}: {download_speed / 1024 / 1024:.2f} MB/s")
```

## 7. Monitoring During Deployment

### Scenario
Deploy a new application version and monitor network behavior.

### Solution
```bash
# Before deployment - capture baseline
sudo netflow -e /tmp/before_deploy.json

# During deployment
sudo netflow &

# After deployment - capture new state
sudo netflow -e /tmp/after_deploy.json

# Compare
python3 << 'EOF'
import json

before = json.load(open("/tmp/before_deploy.json"))
after = json.load(open("/tmp/after_deploy.json"))

before_procs = {p["name"]: p for p in before["processes"]}
after_procs = {p["name"]: p for p in after["processes"]}

print("Bandwidth changes:")
for name in after_procs:
    if name in before_procs:
        before_bw = before_procs[name]["total_bytes_sent"] + before_procs[name]["total_bytes_received"]
        after_bw = after_procs[name]["total_bytes_sent"] + after_procs[name]["total_bytes_received"]
        change = ((after_bw - before_bw) / before_bw * 100) if before_bw > 0 else 0
        print(f"{name}: {change:+.1f}%")
EOF
```

## 8. API Rate Limiting Debug

### Scenario
Your API is hitting rate limits. Find which client is making too many requests.

### Solution
```bash
# Monitor API endpoint
sudo netflow -f "tcp port 8080"

# Export connections
sudo netflow -e /tmp/api_traffic.json

# Analyze request sources
jq -r '.connections[] |
    select(.dst_port == 8080) |
    "\(.src_addr) \(.packets_sent)"' /tmp/api_traffic.json | \
    awk '{arr[$1]+=$2} END {for (ip in arr) print arr[ip], ip}' | \
    sort -rn | head -10
```

## 9. VPN Bandwidth Monitoring

### Scenario
Monitor bandwidth through VPN tunnel.

### Solution
```bash
# Find VPN interface
ip addr | grep -E "tun|wg"

# Monitor VPN interface
sudo netflow -i tun0

# Compare VPN vs regular traffic
sudo netflow -e /tmp/all_traffic.json

# Analyze
jq '{
    vpn_sent: [.connections[] | select(.src_addr | startswith("10.")) | .bytes_sent] | add,
    vpn_recv: [.connections[] | select(.src_addr | startswith("10.")) | .bytes_received] | add,
    total_sent: [.connections[].bytes_sent] | add,
    total_recv: [.connections[].bytes_received] | add
}' /tmp/all_traffic.json
```

## 10. Game Server Monitoring

### Scenario
Monitor game server to find laggy players or DDoS attempts.

### Solution
```bash
# Monitor game port
sudo netflow -f "udp port 27015"  # Example: Source engine games

# Watch for patterns:
# - Many connections from same IP (potential DDoS)
# - Connections with unusual bandwidth (potential cheats)
# - Geographic distribution (using GeoIP)

# Export and analyze
sudo netflow -e /tmp/gameserver.json

# Find top 10 players by bandwidth
jq -r '.connections[] |
    select(.dst_port == 27015) |
    "\(.src_addr) \(.bytes_sent + .bytes_received)"' /tmp/gameserver.json | \
    sort -k2 -rn | head -10
```

## 11. IoT Device Discovery

### Scenario
Find all IoT devices on network and monitor their "phone home" behavior.

### Solution
```bash
# Monitor entire local network
sudo netflow

# Look for devices in Connection tab
# Filter for connections to external IPs

# Export and analyze
sudo netflow -e /tmp/iot_traffic.json

# Find devices making external connections
jq -r '.connections[] |
    select(.src_addr | startswith("192.168.")) |
    select(.dst_addr | startswith("192.168.") | not) |
    "\(.src_addr) -> \(.dst_addr):\(.dst_port)"' /tmp/iot_traffic.json | \
    sort -u
```

## 12. Bandwidth Testing

### Scenario
Test actual bandwidth between two systems.

### Solution
```bash
# On server: Start iperf3 server
iperf3 -s

# On client: Start netflow
sudo netflow -f "port 5201"  # iperf3 port

# On client: Run bandwidth test
iperf3 -c SERVER_IP -t 60

# Watch netflow Process tab for iperf3 process
# Should show real-time bandwidth matching iperf3 output
```

## 13. Torrent Traffic Analysis

### Scenario
Monitor BitTorrent client bandwidth and peer connections.

### Solution
```bash
# Monitor typical BitTorrent ports
sudo netflow -f "portrange 6881-6999"

# Or monitor specific client
ps aux | grep transmission
sudo netflow  # Then watch transmission process

# Export and analyze
sudo netflow -e /tmp/torrent.json

# Count number of peers
jq '[.connections[] |
    select(.process_name == "transmission") |
    .dst_addr] | unique | length' /tmp/torrent.json
```

## 14. DNS Query Monitoring

### Scenario
Find which processes are making excessive DNS queries.

### Solution
```bash
# Monitor DNS traffic
sudo netflow -f "udp port 53"

# Watch for:
# - High packet count with low bytes (many small queries)
# - Unusual processes making DNS queries
# - Queries to non-standard DNS servers

# Export
sudo netflow -e /tmp/dns_traffic.json

# Analyze
jq '.connections[] |
    select(.dst_port == 53) |
    {process: .process_name, queries: .packets_sent, server: .dst_addr}' /tmp/dns_traffic.json
```

## 15. Automated Network Baseline

### Scenario
Establish normal network baseline for anomaly detection.

### Solution
```bash
#!/bin/bash
# baseline.sh - Run for a week to establish normal patterns

BASELINE_DIR="/var/lib/netflow/baseline"
mkdir -p "$BASELINE_DIR"

# Capture every hour
while true; do
    TIMESTAMP=$(date +%Y%m%d_%H%M)
    sudo netflow -e "$BASELINE_DIR/${TIMESTAMP}.json"
    sleep 3600
done &

# After a week, analyze
python3 << 'EOF'
import json
import glob
from collections import defaultdict
import statistics

files = glob.glob("/var/lib/netflow/baseline/*.json")
process_bandwidth = defaultdict(list)

for file in files:
    data = json.load(open(file))
    for proc in data["processes"]:
        name = proc["name"]
        bw = proc["total_bytes_sent"] + proc["total_bytes_received"]
        process_bandwidth[name].append(bw)

print("Normal bandwidth ranges:")
for proc, values in process_bandwidth.items():
    mean = statistics.mean(values)
    stdev = statistics.stdev(values) if len(values) > 1 else 0
    print(f"{proc}: {mean:.0f} ± {stdev:.0f} bytes/s")
EOF
```

These examples demonstrate the versatility of NetFlow for various real-world network monitoring scenarios. Adapt them to your specific needs!
