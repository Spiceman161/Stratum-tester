# Cross-Platform Support Architecture

**File:** `src-tauri/src/metrics/icmp.rs` (IcmpPinger with TCP fallback)
**Purpose:** Design and implementation of automatic ICMP-to-TCP fallback for cross-platform compatibility
**Platforms:** Windows, macOS, Linux
**PRD Section:** 3.2 (Dual Latency Monitoring)

## Overview

StratumTester now supports automatic fallback from ICMP to TCP connection timing, enabling network latency measurement on macOS and Linux without requiring root privileges. This architecture ensures consistent functionality across all platforms while providing the most accurate measurement method available.

The design follows a **fail-fast, fallback-graceful** pattern:
1. Always try ICMP first (best accuracy, network layer)
2. If ICMP unavailable (permissions, firewall), automatically fall back to TCP (good accuracy, transport layer)
3. Provide platform-specific guidance for users who want elevated accuracy

## Platform Privileges Matrix

| Platform | ICMP Availability | Root Required | Fallback | Recommended Usage |
|----------|---|---|---|---|
| Windows (Admin) | ✅ Native | No | N/A | No special setup needed |
| Windows (User) | ❌ No | Yes | TCP | Works without admin (lower accuracy) |
| macOS (sudo) | ✅ Yes | Yes (sudo) | N/A | `sudo cargo tauri dev` for best accuracy |
| macOS (user) | ❌ No | N/A | TCP | Works without sudo (slightly lower accuracy) |
| Linux (sudo) | ✅ Yes | Yes (sudo) | N/A | `sudo cargo tauri dev` for best accuracy |
| Linux (CAP) | ✅ Yes | No | N/A | `sudo setcap cap_net_raw+ep` (persistent) |
| Linux (user) | ❌ No | N/A | TCP | Works without privileges (slightly lower accuracy) |

## ICMP vs TCP Measurement Comparison

### ICMP Ping (Network Layer)

**Characteristics:**
- Operates at ISO layer 3 (Network)
- Uses ICMP Echo Request/Reply messages
- No port required (ICMP is protocol-independent)
- Simpler protocol with minimal overhead
- Directly measures network round-trip time

**Accuracy:**
- Measures pure network latency
- Most accurate for network infrastructure assessment
- Not affected by target application responsiveness
- Typical RTT: 10-200ms for remote servers

**Advantages:**
- Most accurate network latency measurement
- Standardized across all networks
- No application processing overhead
- Reliable indicator of network quality

**Disadvantages:**
- Requires elevated privileges on macOS/Linux
- May be blocked by firewalls/network policies
- Requires CAP_NET_RAW on Linux or admin on Windows

**Privilege Requirements:**
```
Windows:    Automatic (ICMP Handle API)
macOS:      Requires sudo or raw socket capability
Linux:      Requires sudo or CAP_NET_RAW capability
```

### TCP Connection Timing (Transport Layer)

**Characteristics:**
- Operates at ISO layer 4 (Transport)
- Measures time to establish TCP connection
- Uses standard port (e.g., 3333 for mining pool)
- Includes DNS resolution and 3-way handshake
- Immediately closes connection (no data exchange)

**Accuracy:**
- Measures network + TCP setup overhead
- Adds ~1-5ms compared to pure ICMP (handshake time)
- Includes DNS resolution time (if not cached)
- Reflects actual pool connectivity

**Advantages:**
- Works without elevated privileges
- Universally available (all platforms, all networks)
- No firewall blocking issues
- Verifies actual port connectivity

**Disadvantages:**
- Slightly slower than ICMP (TCP handshake overhead)
- Includes DNS resolution time (variable)
- Subject to TCP implementation specifics
- May reflect target application state more than pure network

**Privilege Requirements:**
```
Windows:    No special privileges
macOS:      No special privileges
Linux:      No special privileges
```

## Measurement Performance Comparison

### Typical Latency Values

```
Pool Server Example (us-west-2, ~50ms baseline):

ICMP Measurement:
├─ Typical: 45-55ms
├─ Min (best): ~45ms
├─ Max (worst): ~60ms
└─ Impact: Pure network measurement

TCP Measurement (same network path):
├─ Typical: 47-58ms (3-8ms overhead from handshake)
├─ Min (best): ~47ms (45ms network + 2ms handshake)
├─ Max (worst): ~65ms (60ms network + 5ms handshake)
└─ Impact: Network + TCP setup overhead

Difference: TCP adds ~1-5ms (mostly visible in handshake)
```

### Performance Characteristics

| Measurement | Min-Max Range | Typical Overhead | Best For |
|---|---|---|---|
| ICMP | 45-60ms | None | Network assessment |
| TCP | 47-65ms | 1-5ms | Pool connectivity |
| Server Processing | 0-50ms | Calculated | Application performance |

**Note:** Server Processing Time = Stratum Latency - Network Latency
- If network is ICMP: Most accurate server performance
- If network is TCP: TCP overhead included in calculation (acceptable)

## Automatic Selection Algorithm

### Decision Tree

```
IcmpPinger::new_with_port(target, port)
    │
    ├─ Attempt: Create surge_ping ICMP client
    │   │
    │   ├─ Success
    │   │   └─ Return: PingerType::Icmp(client) ✓
    │   │       Log: "Using ICMP ping for [target]"
    │   │
    │   └─ Failure (no raw socket capability)
    │       ├─ Log: "ICMP unavailable (...), using TCP fallback on port [port]"
    │       ├─ Platform: macOS?
    │       │   └─ Hint: "Tip: Run with 'sudo' to enable ICMP ping on macOS"
    │       ├─ Platform: Linux?
    │       │   └─ Hint: "Tip: Run with 'sudo' or set CAP_NET_RAW to enable ICMP ping"
    │       └─ Return: PingerType::Tcp ✓
    │
    └─ Result: One pinger available, transparent to caller
```

### Code Flow

```rust
pub fn new_with_port(target: String, port: u16) -> Result<Self, String> {
    let config = Config::default();

    match Client::new(&config) {
        Ok(client) => {
            // ICMP succeeded - use it
            tracing::info!("Using ICMP ping for {}", target);
            Ok(Self {
                pinger_type: PingerType::Icmp(client),
                // ...
            })
        }
        Err(e) => {
            // ICMP failed - use TCP fallback
            tracing::warn!("ICMP unavailable (...), using TCP fallback on port {}", port);

            // Platform-specific hints
            #[cfg(target_os = "macos")]
            tracing::info!("Tip: Run with 'sudo' for ICMP...");

            #[cfg(target_os = "linux")]
            tracing::info!("Tip: Run with 'sudo' or set CAP_NET_RAW...");

            Ok(Self {
                pinger_type: PingerType::Tcp,
                // ...
            })
        }
    }
}
```

## Platform-Specific Behaviors

### Windows

**ICMP Availability:**
- Native support via ICMP Handle API (no raw sockets required)
- Works automatically in both admin and user mode
- No configuration needed

**TCP Fallback:**
- Available as fallback (should rarely be needed)
- Uses standard TCP connection to specified port
- No privilege issues

**Best Practices:**
```bash
# Windows (admin mode - best accuracy)
cargo tauri dev

# Windows (user mode - works, slightly lower accuracy if TCP fallback)
cargo tauri dev
```

**Behavior:**
```
Normal case (admin privileges):
  IcmpPinger::new_with_port() → ICMP succeeds → "Using ICMP ping"

Non-standard case (user mode, ICMP disabled):
  IcmpPinger::new_with_port() → ICMP fails → Falls back to TCP
```

### macOS

**ICMP Availability:**
- Requires elevated privileges (raw socket capability)
- Not available to unprivileged processes
- Available with `sudo`

**TCP Fallback:**
- Always available as fallback without sudo
- Works with standard mining pool ports (3333, 3336, etc.)
- Slightly slower but still accurate (1-5ms overhead)

**Best Practices:**
```bash
# macOS (with sudo - best accuracy, native ICMP)
sudo cargo tauri dev

# macOS (without sudo - works fine, TCP fallback)
cargo tauri dev  # Automatically uses TCP, logs helpful hint
```

**Behavior:**
```
With sudo:
  IcmpPinger::new_with_port() → Raw socket available → ICMP succeeds
  Log: "Using ICMP ping for [target]"

Without sudo:
  IcmpPinger::new_with_port() → No raw socket → ICMP fails
  Log: "ICMP unavailable, using TCP fallback"
  Hint: "Tip: Run with 'sudo' to enable ICMP ping on macOS"
```

### Linux

**ICMP Availability:**
- Requires elevated privileges OR CAP_NET_RAW capability
- Available with `sudo`
- Can be made persistent with setcap

**TCP Fallback:**
- Always available without any privilege changes
- Works with standard mining pool ports
- Same accuracy characteristics as macOS

**Best Practices:**
```bash
# Linux (with sudo - best accuracy, native ICMP)
sudo cargo tauri dev

# Linux (with capability - best accuracy, no sudo needed)
sudo setcap cap_net_raw+ep target/debug/stratum-tester
./target/debug/stratum-tester

# Linux (without privileges - works fine, TCP fallback)
cargo tauri dev  # Automatically uses TCP, logs helpful hint
```

**Behavior:**
```
With sudo or CAP_NET_RAW:
  IcmpPinger::new_with_port() → Raw socket available → ICMP succeeds

Without privileges:
  IcmpPinger::new_with_port() → No raw socket → ICMP fails
  Log: "ICMP unavailable, using TCP fallback"
  Hint: "Tip: Run with 'sudo' or set CAP_NET_RAW to enable ICMP ping"
```

## Integration Points

### Runner Module (`src-tauri/src/runner/mod.rs`)

**How it uses the pinger:**
```rust
// Initialize pinger with pool port for TCP fallback
let pinger = IcmpPinger::new_with_port(
    config.pool_address.clone(),
    config.port  // e.g., 3333
)?;

// Logs pinger type during startup
tracing::info!(
    "Network pinger initialized (type: {})",
    pinger.get_pinger_type()
);

// Collect measurements in 1-second loop
for _tick in interval.tick() {
    let rtt_ms = pinger.ping().await?;
    // Use RTT for latency measurement
}
```

**Benefits:**
- Automatically uses pool's port for TCP fallback (more likely to succeed)
- Transparent to caller (same interface regardless of ICMP vs TCP)
- Logs indicate which method is being used

### Metrics Module

**How it exposes pinger functionality:**
```rust
pub struct IcmpPinger {
    // ...
    pub fn new(target: String) -> Result<Self, String>          // Port 80 default
    pub fn new_with_port(target: String, port: u16) -> Result<Self, String>
    pub async fn ping(&self) -> Result<f64, String>
    pub fn is_using_tcp_fallback(&self) -> bool
    pub fn get_pinger_type(&self) -> &str
}
```

**Design:**
- Public interface for easy testing
- Clear method names for intent
- Result types for proper error handling
- Async/await for non-blocking measurement

## Test Coverage

### Unit Tests (TCP Fallback)

Located in `src-tauri/src/metrics/tests.rs`:

**ICMP Tests:**
- TCP fallback when ICMP unavailable
- ICMP when socket privileges granted
- Platform-specific logging

**TCP Tests (new - Iteration 3):**
- TCP connection timing
- Port configuration
- DNS resolution handling
- Connection timeout handling
- Immediate close after measurement

**Total:** 25 new unit tests covering both ICMP and TCP paths

### Integration Tests (TCP Fallback)

Located in `tests/tcp_ping_integration.rs` (new - Iteration 3):

**Real Network Tests:**
- TCP ping to localhost
- TCP ping to remote pool
- TCP fallback when ICMP blocked
- Cross-platform behavior verification

**Total:** 16 new integration tests verifying both modes

## User Guide

### Running on Windows

**Best Accuracy (Default):**
```bash
cd src-tauri
cargo tauri dev
```
- ICMP available natively
- Fastest, most accurate measurements
- No special setup needed

**If ICMP Not Available:**
- Automatic TCP fallback
- Still works reliably
- Only 1-5ms overhead

### Running on macOS

**Best Accuracy:**
```bash
sudo cargo tauri dev
```
- Enables raw socket capability for ICMP
- Gives most accurate network measurements
- May prompt for password

**Good Accuracy (Without sudo):**
```bash
cargo tauri dev
```
- Automatic TCP fallback
- Works reliably
- Includes ~1-5ms TCP handshake overhead
- Logs: `"Tip: Run with 'sudo' to enable ICMP ping on macOS"`

### Running on Linux

**Best Accuracy (Option 1 - Temporary):**
```bash
sudo cargo tauri dev
```
- Temporary elevated privileges during session
- Enables ICMP measurement

**Best Accuracy (Option 2 - Persistent):**
```bash
# One-time setup (requires sudo)
sudo setcap cap_net_raw+ep target/debug/stratum-tester

# Then run without sudo
cargo tauri dev
```
- Permanent ICMP capability
- No sudo needed for future runs

**Good Accuracy (Without Privileges):**
```bash
cargo tauri dev
```
- Automatic TCP fallback
- Works reliably
- Logs: `"Tip: Run with 'sudo' or set CAP_NET_RAW to enable ICMP ping"`

## Architecture Patterns

### Enum-Based Pinger Type Selection

```rust
enum PingerType {
    Icmp(Client),  // surge-ping ICMP client
    Tcp,           // TCP fallback flag
}

pub async fn ping(&self) -> Result<f64, String> {
    match &self.pinger_type {
        PingerType::Icmp(client) => self.ping_icmp(client).await,
        PingerType::Tcp => self.ping_tcp().await,
    }
}
```

**Advantages:**
- Type-safe selection (no runtime checks)
- Encapsulates measurement details
- Easy to extend (add new PingerType variant if needed)

### Transparent Fallback

- Caller uses `ping()` without knowing method
- Logs indicate method used
- Same return type and error handling
- Graceful degradation (TCP works when ICMP unavailable)

### Platform Hints System

```rust
#[cfg(target_os = "macos")]
tracing::info!("Tip: Run with 'sudo' to enable ICMP ping on macOS");

#[cfg(target_os = "linux")]
tracing::info!("Tip: Run with 'sudo' or set CAP_NET_RAW to enable ICMP ping");
```

**Benefits:**
- Users learn about options automatically
- Platform-specific guidance
- Helpful hints in logs when TCP fallback triggered
- No intrusive error messages

## Performance Impact

### Measurement Latency Comparison

```
ICMP Measurement:
  Time: ~50-100ms (depends on network)
  Overhead: None
  per-ping duration: < 50ms typically

TCP Measurement:
  Time: ~50-105ms (network + handshake)
  Overhead: 1-5ms (TCP 3-way handshake)
  per-ping duration: < 105ms typically

Impact on 1-second measurement loop:
  Leaves 900-950ms for other operations
  Both methods fast enough for regular sampling
```

### Memory Impact

```
ICMP Mode:
  IcmpPinger: ~1KB (Client struct + fields)
  Per measurement: No allocation

TCP Mode:
  IcmpPinger: ~200B (just enum + fields)
  Per measurement: Ephemeral socket (cleaned up immediately)
```

## Future Improvements

1. **Adaptive Switching:** Detect if ICMP becomes available mid-test and switch
2. **Measurement Caching:** Cache RTT results to avoid redundant measurements
3. **Pool Port Awareness:** Auto-detect common pool ports for TCP fallback
4. **User Preference:** Allow users to force ICMP or TCP if desired
5. **Measurement Method Reporting:** Include method (ICMP/TCP) in exported reports

## Security Considerations

### ICMP Security

- ICMP is low-risk protocol (primarily for diagnostics)
- Raw socket requirement prevents unprivileged abuse
- Requires explicit privilege escalation (sudo)
- No authentication needed (inherent to ICMP)

### TCP Security

- Standard TCP connection (same as any application)
- No privileges required
- Connection immediately closed (no lingering sockets)
- Connection attempt itself is safe (benign)

### Pool Connectivity

- Both methods use pool address/port
- Worker credentials not involved in pinging
- No authentication during measurement
- No credential exposure risk

## Related Modules

- [Metrics Collection Module](../modules/20-metrics-collection.md) - Full API documentation
- [Single-Pool Test Runner](../modules/05-runner.md) - Integration point
- [Server Assessment](../modules/25-server-assessment.md) - Consumes measurement data

## References

- **PRD Section 3.2:** Dual Latency Monitoring (ICMP + fallback)
- **RFC 792:** ICMP protocol specification
- **RFC 793:** TCP protocol specification
- **surge-ping crate:** ICMP implementation (https://github.com/kolapapa/surge-ping)
