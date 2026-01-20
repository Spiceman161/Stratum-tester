# TCP Ping Fallback

**File:** `src-tauri/src/multi/tcp_ping.rs`

**Purpose:** Provide TCP-based latency measurement when ICMP ping is unavailable (no privileges or firewall-blocked)

**Dependencies:**
- `tokio::net::TcpStream` - Async TCP connection
- `tokio::time::{timeout, Instant}` - Timeout enforcement and timing
- `std::net::IpAddr` - IP address representation

## Overview

TCP Ping Fallback is a cross-platform latency measurement mechanism that measures network latency by timing TCP connection establishment. This module is essential for Linux environments and unprivileged Windows/macOS processes where ICMP Echo Request requires elevated privileges.

The implementation measures the complete TCP 3-way handshake (SYN → SYN-ACK → ACK) as a proxy for network latency. While slightly higher than ICMP measurements due to protocol overhead, TCP ping provides a reasonable estimate of network round-trip time without requiring root or administrator privileges.

**Key Use Cases:**
1. **Linux without elevated privileges** - Linux requires CAP_NET_RAW or root for ICMP
2. **Unprivileged Windows processes** - Windows requires admin for raw sockets
3. **Firewall-blocked ICMP** - Some networks block ICMP but allow TCP
4. **Multi-pool testing fallback** - When SharedIcmpPinger fails, tcp_ping provides measurements for all 10 concurrent tests

**Integration with Multi-Pool Testing (PRD Section 3.8):**
- MultiTestManager creates SharedIcmpPinger during initialization
- If SharedIcmpPinger creation fails, `shared_pinger` field is set to None
- In run_test_loop, when shared_pinger is None, tcp_ping() is used instead
- This ensures all tests receive latency measurements even on Linux

## Key Components

### Function: `pub async fn tcp_ping(target: IpAddr, port: u16) -> Result<Duration, String>`

**Purpose:** Measure latency using TCP connection time as fallback metric

**Arguments:**
- `target: IpAddr` - Target IP address (IPv4 or IPv6)
- `port: u16` - Target port to connect to (typically mining pool's Stratum port like 3333)

**Returns:**
- `Ok(Duration)` - TCP connection time (measures 3-way handshake)
- `Err(String)` - Connection failed with error description

**Measurement Process:**
1. Record start time using `tokio::time::Instant::now()`
2. Attempt TCP connection with 5-second timeout
3. On success: Calculate elapsed time, close connection, return Duration
4. On connection error: Return error message
5. On timeout: Return timeout error message

**Timing Details:**
- Total timeout: 5 seconds (enforced via `tokio::time::timeout()`)
- Measurement includes:
  - TCP SYN transmission
  - SYN-ACK reception from server
  - ACK transmission back to server
  - No payload exchange (connection only)
- Closes immediately after establishment (automatic via drop)

**Example:**
```rust
use std::net::IpAddr;
use stratum_test::multi::tcp_ping;

#[tokio::main]
async fn main() -> Result<(), String> {
    // Measure latency to pool on standard Stratum port
    let target: IpAddr = "us1.slushpool.com".parse()
        .map_err(|_| "Invalid IP".to_string())?;

    let latency = tcp_ping(target, 3333).await?;
    println!("TCP latency: {:.1}ms", latency.as_secs_f64() * 1000.0);

    Ok(())
}
```

**Error Handling:**

| Error Case | Message | Typical Cause |
|-----------|---------|--------------|
| Connection refused | `"TCP connect failed: Connection refused"` | Port is closed |
| Connection timeout | `"TCP connect timeout (5s)"` | Host unreachable or slow network |
| Network unreachable | `"TCP connect failed: Network unreachable"` | No route to host |
| Permission denied | `"TCP connect failed: Permission denied"` | Firewall blocking |

**Use in Multi-Pool Manager:**
```rust
// In MultiTestManager::run_test_loop()
let icmp_ping_ms = match &shared_pinger {
    Some(pinger) => {
        // ICMP available - use it
        match pinger.ping(target).await {
            Ok(rtt) => Some(rtt.as_secs_f64() * 1000.0),
            Err(_) => None,
        }
    }
    None => {
        // ICMP not available - use TCP fallback
        match tcp_ping(target, config.port).await {
            Ok(rtt) => Some(rtt.as_secs_f64() * 1000.0),
            Err(_) => None,
        }
    }
};
```

**Performance Characteristics:**
- **ICMP comparison:** TCP is typically 2-5ms slower due to handshake overhead
- **Typical latency:** 10-300ms depending on network distance
- **Timeout behavior:** Failed connections error quickly (< 1 second) unless truly unreachable
- **Concurrency:** Fully async, hundreds of concurrent tcp_ping calls possible

**Cross-Platform Behavior:**

| Platform | ICMP Available | tcp_ping Usage | Notes |
|----------|---|---|---|
| Windows (admin) | ✅ Yes | Fallback only | ICMP preferred |
| Windows (user) | ❌ No | Primary | No raw socket access |
| macOS (sudo) | ✅ Yes | Fallback only | ICMP preferred |
| macOS (user) | ❌ No | Primary | Requires elevated privileges |
| Linux (root) | ✅ Yes | Fallback only | ICMP preferred |
| Linux (user) | ❌ No | Primary | Requires CAP_NET_RAW capability |

**Related Modules:**
- [Multi-Pool Testing](../modules/40-multi-pool-testing.md) - Uses tcp_ping as fallback in run_test_loop()
- [Metrics Collection](../modules/20-metrics-collection.md) - IcmpPinger handles primary ICMP logic and describes fallback strategy
- [Cross-Platform Support Architecture](../architecture/cross-platform-support.md) - Architecture rationale

## Timeout Behavior

TCP connection attempts have different characteristics depending on target state:

**Immediate Success** (< 100ms):
- Server actively listening on port
- Typical latency measurement
- Example: `Ok(Duration::from_millis(45))`

**Connection Refused** (< 100ms):
- Port is closed/not listening
- Returns error immediately
- Example: `Err("TCP connect failed: Connection refused")`

**Network Unreachable** (< 1 second):
- No route to target
- OS reports error before timeout
- Example: `Err("TCP connect failed: Network unreachable")`

**Timeout** (5 seconds):
- Host exists but not responding to TCP
- Firewall silently dropping SYN packets
- Example: `Err("TCP connect timeout (5s)")`

## Implementation Details

### Connection Closure

```rust
match result {
    Ok(Ok(_stream)) => {
        // Connection successful
        let latency = start.elapsed();
        // _stream is automatically dropped here, closing connection
        Ok(latency)
    }
    // ... error cases
}
```

The stream is closed immediately after measurement without sending/receiving any data. This is efficient and avoids leaving idle connections.

### Timeout Enforcement

```rust
let result = timeout(
    Duration::from_secs(5),
    TcpStream::connect((target, port)),
)
.await;
```

The 5-second timeout ensures we don't wait indefinitely for unresponsive targets. This is crucial for multi-pool testing where slow responses on one pool shouldn't block other tests.

### Duration Measurement

```rust
let start = Instant::now();
// ... connection attempt ...
let latency = start.elapsed();  // Returns Duration
```

Uses `tokio::time::Instant` for accurate timing (microsecond precision), returning a `Duration` that can be converted to various units (seconds, milliseconds, microseconds, nanoseconds).

## Test Coverage

The module includes 17 comprehensive tests in `src-tauri/src/multi/tcp_ping.rs`:

**Success Cases:**
- `test_tcp_ping_localhost_returns_duration` - Localhost connection timing
- `test_tcp_ping_ipv4_localhost` - IPv4 loopback address
- `test_tcp_ping_ipv6_localhost` - IPv6 loopback address (::1)
- `test_tcp_ping_measures_latency_accurately` - Non-zero, reasonable latency
- `test_tcp_ping_latency_units` - Correct Duration return type

**Timeout Cases:**
- `test_tcp_ping_unreachable_network` - RFC 5737 TEST-NET-1 (192.0.2.0/24)
- `test_tcp_ping_timeout_takes_less_than_6_seconds` - Timeout enforcement
- `test_tcp_ping_timeout_message` - Error message correctness

**Connection Refused:**
- `test_tcp_ping_connection_refused` - Port 1 typically closed
- `test_tcp_ping_closed_port_returns_error` - High port unlikely to be open

**Error Messages:**
- `test_tcp_ping_error_message_format` - Non-empty, descriptive errors

**Concurrency:**
- `test_tcp_ping_multiple_concurrent` - Multiple concurrent pings
- `test_tcp_ping_sequential` - Sequential pings with same target

**Edge Cases:**
- `test_tcp_ping_min_port` - Port 1 (minimum valid)
- `test_tcp_ping_max_port` - Port 65535 (maximum valid)
- `test_tcp_ping_stratum_default_v1_port` - Port 3333 (V1 default)
- `test_tcp_ping_stratum_default_v2_port` - Port 3336 (V2 default)
- `test_tcp_ping_result_type` - Verify Result<Duration, String>
- `test_tcp_ping_both_ipv4_variants` - IPv4 addresses

**Test Results:**
All tests pass locally. Tests handle platform variations (some ports may be open on test systems).

## Integration Patterns

### With MultiTestManager

When ICMP is unavailable, tcp_ping provides fallback measurements:

```rust
// In MultiTestManager::new()
let shared_pinger = match SharedIcmpPinger::new().await {
    Ok(pinger) => Some(Arc::new(pinger)),
    Err(e) => {
        tracing::warn!("ICMP unavailable, using TCP fallback: {}", e);
        None  // Signal to use tcp_ping instead
    }
};

// In run_test_loop()
let icmp_ping_ms = match &shared_pinger {
    Some(pinger) => pinger.ping(target).await.ok().map(|d| d.as_secs_f64() * 1000.0),
    None => tcp_ping(target, config.port).await.ok().map(|d| d.as_secs_f64() * 1000.0),
};
```

### With Dashboard Updates

Measurements from tcp_ping are processed identically to ICMP measurements:

```rust
// Both ICMP and TCP measurements become this structure
let measurement = LatencyMeasurement {
    timestamp: chrono::Utc::now(),
    icmp_ping_ms: Some(45.3),  // From tcp_ping or ICMP
    stratum_latency_ms: Some(78.1),
    connection_active: true,
};
```

### With Report Generation

TCP ping measurements are stored in the same LatencyMeasurement fields as ICMP:
- Statistics calculated identically
- Color coding uses same thresholds
- Reports show "Network Latency" without distinguishing ICMP vs TCP

## PRD References

- **Section 3.2 (F2.6):** Dual Latency Monitoring with TCP fallback
  - "When ICMP unavailable, measure network latency via TCP connection time"
  - TCP fallback requires no special privileges

- **Section 3.8 (F8.6):** Multi-Pool Testing - Shared ICMP Pinger
  - SharedIcmpPinger may be None if ICMP unavailable
  - tcp_ping provides fallback measurements for all 10 concurrent tests

## Configuration

Hard-coded values in tcp_ping implementation:
- **Timeout:** 5 seconds (enforced via tokio::time::timeout)
- **Target type:** IpAddr (supports both IPv4 and IPv6)
- **Port:** Configurable per call (typically mining pool port)

## Performance Notes

- **Per-measurement overhead:** < 1ms processing
- **Network latency:** 10-300ms typical (depends on network)
- **Failed connections:** Return error quickly (< 1 second unless timeout)
- **Concurrent calls:** Fully async, no blocking, unlimited concurrency
- **Memory:** Single Duration object per measurement
- **CPU:** Negligible, just timing operations

## Security Considerations

- **Privilege requirement:** None (uses standard TCP sockets)
- **Credentials:** No credentials involved in tcp_ping
- **Timeouts:** Enforced to prevent resource exhaustion
- **Connection closes:** Immediate, no lingering connections
- **Network exposure:** Only connects to configured pool address/port

## Limitations and Tradeoffs

**Accuracy Tradeoff:**
- TCP measurements are 2-5ms higher than ICMP on average
- TCP 3-way handshake adds protocol overhead
- Acceptable for mining pool diagnostics

**Connection Requirement:**
- Requires target to accept TCP connections on specified port
- Won't work if port is firewalled (but gives clear timeout error)

**Timeout Duration:**
- 5-second timeout is hardcoded (not configurable)
- Appropriate for typical network conditions
- May be too aggressive for satellite/high-latency links (future enhancement)

## Related Modules

- [Multi-Pool Testing](../modules/40-multi-pool-testing.md) - Primary consumer, uses in run_test_loop when ICMP unavailable
- [Metrics Collection](../modules/20-metrics-collection.md) - Describes ICMP fallback strategy and platform behavior
- [Cross-Platform Support Architecture](../architecture/cross-platform-support.md) - Platform-specific privilege and behavior discussion

---

## Testing

See: `src-tauri/src/multi/tcp_ping.rs` (17 unit tests)

**Test Categories:**
- Success cases (5 tests) - Connection establishment timing
- Timeout cases (3 tests) - Timeout enforcement and error reporting
- Connection refused (2 tests) - Port closed scenarios
- Error messages (1 test) - Error format validation
- Concurrency (2 tests) - Multiple concurrent and sequential pings
- Edge cases (4 tests) - Port boundaries and Stratum port defaults

**Running Tests:**
```bash
cargo test multi::tcp_ping --lib
cargo test --test multi_tcp_ping  # If integration tests exist
```

---

**Last Updated:** Phase 3 (Linux Support) - TCP Ping Fallback Implementation
**Module Number:** 43
