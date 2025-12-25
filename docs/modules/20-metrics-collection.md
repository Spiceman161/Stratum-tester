# Metrics Collection

**Files:**
- `src-tauri/src/metrics/icmp.rs` - ICMP network measurement
- `src-tauri/src/metrics/collector.rs` - Measurement orchestration
- `src-tauri/src/metrics/tracker.rs` - Statistical aggregation
- `src-tauri/src/metrics/mod.rs` - Helper functions and re-exports

**Purpose:** Dual latency monitoring system combining ICMP ping (network-level) and Stratum response time (application-level) measurement with statistical aggregation
**Dependencies:**
- `surge-ping` - ICMP Echo Request/Reply implementation
- `tokio` - Async runtime and timing
- `chrono` - Timestamp generation
- `crate::models::{ConnectionConfig, LatencyMeasurement}`
- `crate::stratum::v1::StratumV1Client`

## Overview

The Metrics Collection system provides dual-layer latency monitoring for mining pool connection quality assessment as specified in PRD Section 3.2. It measures both network-level latency (ICMP ping) and application-level latency (Stratum protocol response time) simultaneously, enabling server processing time calculation (PRD Section 3.7) and comprehensive quality assessment.

The system consists of four key components:
1. **IcmpPinger** - ICMP Echo Request/Reply using surge-ping with hostname resolution
2. **MetricsCollector** - Orchestrates both measurement types and coordinates with LatencyTracker for statistics
3. **LatencyTracker** - Maintains rolling statistics (min/avg/max/jitter) from measurement stream
4. **Helper Functions** - Jitter calculation and packet loss percentage utilities

The architecture supports graceful degradation: if ICMP is unavailable (firewall-blocked, unprivileged process), measurements continue with Stratum-only data. The 1-second measurement interval enables responsive dashboard updates while capturing enough samples for statistical validity (60+ measurements in a standard test).

## Key Components

### Struct: `IcmpPinger`

**File:** `src-tauri/src/metrics/icmp.rs`
**Purpose:** Encapsulate ICMP Echo Request/Reply operations with automatic TCP fallback for network latency measurement (cross-platform compatible)

**Fields:**
- `target: String` - IP address or hostname to ping
- `port: u16` - Port for TCP fallback (typically pool port like 3333)
- `pinger_type: PingerType` - Either `Icmp(Client)` or `Tcp` for fallback
- `sequence: AtomicU16` - Incrementing sequence number for ICMP identification

**Features:**
- Automatic fallback from ICMP to TCP connection timing
- Works on Windows, macOS, and Linux without root when using TCP
- Platform-specific logging hints for privilege escalation
- Configurable TCP port for mining pool connections

**Example:**
```rust
use crate::metrics::IcmpPinger;

// Create pinger with automatic ICMP/TCP selection
// First tries ICMP, falls back to TCP on port 3333 if unavailable
let pinger = IcmpPinger::new_with_port("us1.stratum.slushpool.com".to_string(), 3333)?;

// Measure round-trip time (uses ICMP or TCP internally)
let rtt_ms = pinger.ping().await?;
println!("Network RTT: {:.1}ms", rtt_ms);

// Check which pinger type is being used
if pinger.is_using_tcp_fallback() {
    println!("Using TCP fallback (ICMP requires root privileges)");
} else {
    println!("Using ICMP (native network layer measurement)");
}
```

### Method: `fn new(target: String) -> Result<Self, String>`

**Purpose:** Create new pinger with automatic ICMP/TCP selection (uses port 80 for TCP fallback)
**Arguments:**
- `target: String` - IP address (e.g., "8.8.8.8") or hostname (e.g., "pool.example.com")

**Returns:**
- `Ok(IcmpPinger)` - Successfully created pinger (may use ICMP or TCP internally)
- `Err(msg)` - Both ICMP and TCP failed (should not happen in normal operation)

**Behavior:**
1. Try to create ICMP client first (requires root on macOS/Linux)
2. If ICMP succeeds: Use ICMP for all future pings
3. If ICMP fails: Fall back to TCP on port 80
4. Log info/warning messages indicating which method is being used

**Cross-Platform Behavior:**
| Platform | ICMP Available | Fallback | Typical Behavior |
|----------|---|---|---|
| Windows (admin) | ✅ Yes | N/A | Uses ICMP natively |
| Windows (user) | ❌ No | TCP | Falls back to TCP automatically |
| macOS (sudo) | ✅ Yes | N/A | Uses ICMP with elevated privs |
| macOS (user) | ❌ No | TCP | Falls back to TCP automatically |
| Linux (sudo) | ✅ Yes | N/A | Uses ICMP with elevated privs |
| Linux (user) | ❌ No | TCP | Falls back to TCP automatically |

**Example with Error Handling:**
```rust
match IcmpPinger::new("1.1.1.1".to_string()) {
    Ok(pinger) => {
        println!("Pinger created (type: {})", pinger.get_pinger_type());
    }
    Err(e) => {
        eprintln!("Pinger initialization failed: {}", e);
        // Continue with Stratum-only measurement
    }
}
```

**Related Modules:**
- [Metrics Collection](../modules/20-metrics-collection.md) - MetricsCollector handles creation errors gracefully
- [Cross-Platform Support Architecture](../architecture/cross-platform-support.md) - Design rationale and platform specifics
- PRD Section 3.2 - Dual latency monitoring (ICMP primary, TCP fallback)

### Method: `fn new_with_port(target: String, port: u16) -> Result<Self, String>`

**Purpose:** Create new pinger for target address with specified port for TCP fallback
**Arguments:**
- `target: String` - IP address (e.g., "8.8.8.8") or hostname (e.g., "us1.stratum.slushpool.com")
- `port: u16` - Port to use for TCP fallback (e.g., 3333 for mining pool, 80 for HTTP)

**Returns:**
- `Ok(IcmpPinger)` - Successfully created pinger (may use ICMP or TCP internally)
- `Err(msg)` - Both ICMP and TCP failed

**Behavior:**
1. Attempt to create surge_ping ICMP client
2. If successful (ICMP available):
   - Log: `"Using ICMP ping for [target]"`
   - Store `PingerType::Icmp(client)`
   - Port is stored but not used for ICMP
3. If ICMP fails (permissions, firewall):
   - Log warning: `"ICMP unavailable (...), using TCP ping fallback on port [port]"`
   - Platform-specific hint for macOS: `"Tip: Run with 'sudo' to enable ICMP ping on macOS"`
   - Platform-specific hint for Linux: `"Tip: Run with 'sudo' or set CAP_NET_RAW capability to enable ICMP ping"`
   - Store `PingerType::Tcp` with target and port
4. Return success with appropriate pinger type

**Typical Usage (called from runner module):**
```rust
// Create pinger using pool's Stratum port for TCP fallback
let pinger = IcmpPinger::new_with_port(
    config.pool_address.clone(),
    config.port  // e.g., 3333
)?;
```

**Performance Implications:**
- **ICMP:** Network layer measurement, fastest (1-5ms per ping)
- **TCP:** Transport layer measurement, slightly slower due to 3-way handshake (2-10ms per ping)
- **Difference:** TCP adds ~1-5ms compared to ICMP

**Related Modules:**
- [Single-Pool Test Runner](../modules/05-runner.md) - Calls `new_with_port()` during initialization
- [Cross-Platform Support Architecture](../architecture/cross-platform-support.md) - Architecture rationale

### Method: `async fn ping(&self) -> Result<f64, String>`

**Purpose:** Perform network latency measurement (ICMP or TCP based on availability)
**Returns:**
- `Ok(rtt_ms)` - Round-trip time in milliseconds as f64
- `Err(msg)` - Measurement failed

**Measurement Flow:**
1. Check `pinger_type`:
   - If `Icmp(client)`: Call `ping_icmp(client)`
   - If `Tcp`: Call `ping_tcp()`
2. Return result to caller

**ICMP Measurement Process:**
1. Parse target as IP address, fallback to DNS hostname resolution
2. Increment sequence number for identification
3. Prepare 56-byte ICMP payload (standard ping size)
4. Create pinger for target IP with process ID as identifier
5. Send Echo Request with payload and sequence
6. Record start time
7. Wait for Echo Reply (up to 2-second timeout)
8. Calculate elapsed time
9. Convert to milliseconds

**TCP Measurement Process:**
1. Format address as `target:port`
2. Record start time
3. Attempt TCP connection with 5-second timeout
4. If successful: calculate elapsed time and close stream
5. Convert elapsed time to milliseconds
6. Return measurement (includes TCP handshake overhead)

**Timing Details (ICMP):**
- Timeout: 2 seconds (hardcoded in Config)
- Payload: 56 bytes (standard, same as Unix ping)
- Identifier: Process ID (OS-provided unique value)
- Sequence: Auto-incrementing U16 (supports up to 65535 pings)

**Timing Details (TCP):**
- Timeout: 5 seconds for connection attempt
- Includes: DNS resolution (if applicable), TCP 3-way handshake, immediate close
- No payload exchange (connection only)

**Error Handling (ICMP):**
- Invalid target address: `"Invalid target address: [reason]"`
- Hostname resolution failed: `"Failed to resolve hostname [name]: [reason]"`
- No addresses for hostname: `"No addresses found for [hostname]"`
- Ping failed (timeout/firewall): `"ICMP ping failed: [reason]"`

**Error Handling (TCP):**
- Connection timeout: `"TCP ping failed: operation timed out"`
- Connection refused: `"TCP ping failed: connection refused"`
- Invalid address: `"TCP ping failed: [reason]"`

**Example:**
```rust
let pinger = IcmpPinger::new_with_port("pool.example.com".to_string(), 3333)?;

// Single measurement
let rtt = pinger.ping().await?;
println!("RTT: {:.1}ms (may be ICMP or TCP)", rtt);

// Multiple measurements (e.g., in loop)
for i in 0..10 {
    match pinger.ping().await {
        Ok(rtt) => println!("Ping {}: {:.1}ms", i + 1, rtt),
        Err(e) => eprintln!("Ping {} failed: {}", i + 1, e),
    }
}
```

**Performance:**
- ICMP typical latency: 10-200ms (network dependent)
- TCP typical latency: 10-205ms (network + handshake overhead)
- Process per measurement: < 1ms
- Resolution: milliseconds (f64 allows sub-millisecond precision)

**DNS Behavior:**
- Direct IP addresses: No DNS lookup
- Hostnames: Performs blocking DNS resolution (fast for cached results)
- First resolution: Caches in OS, subsequent pings use cached IP
- Pool addresses: Typically resolve to single A record

**Related Modules:**
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - Parallel measurement of Stratum latency
- [Server Assessment](../modules/25-server-assessment.md) - Uses network latency as baseline for server processing time

### Method: `fn is_using_tcp_fallback(&self) -> bool`

**Purpose:** Check if pinger is currently using TCP fallback instead of ICMP
**Returns:**
- `true` - TCP fallback is being used (ICMP was unavailable)
- `false` - ICMP is being used (native network layer measurement)

**Example:**
```rust
let pinger = IcmpPinger::new_with_port("pool.example.com".to_string(), 3333)?;

if pinger.is_using_tcp_fallback() {
    println!("Using TCP fallback (ICMP requires elevated privileges)");
} else {
    println!("Using ICMP (best accuracy, native network layer)");
}
```

**Use Case:** Informing user about measurement method quality in logs or UI

### Method: `fn get_pinger_type(&self) -> &str`

**Purpose:** Get human-readable description of pinger type
**Returns:**
- `"ICMP"` if using ICMP
- `"TCP"` if using TCP fallback

**Example:**
```rust
let pinger = IcmpPinger::new_with_port("pool.example.com".to_string(), 3333)?;
println!("Pinger type: {}", pinger.get_pinger_type());
// Output: "ICMP" or "TCP"
```

**Use Case:** Logging and debugging pinger selection

### Method: `async fn is_icmp_available(&self) -> bool`

**Purpose:** Check if ICMP is accessible (not firewall-blocked)
**Returns:**
- `true` - At least one ICMP ping succeeded
- `false` - ICMP ping failed (firewall, timeout, permissions)

**Behavior:** Single call to `ping()` converted to bool result (ignores error details)

**Example:**
```rust
let pinger = IcmpPinger::new("8.8.8.8".to_string()).ok();

if let Some(p) = pinger {
    if p.is_icmp_available().await {
        println!("ICMP is blocked");
    } else {
        println!("ICMP is accessible");
    }
}
```

**Use Case:** MetricsCollector uses this during startup to determine whether to enable ICMP measurements throughout the test.

---

### Struct: `MetricsCollector`

**File:** `src-tauri/src/metrics/collector.rs`
**Purpose:** Orchestrate simultaneous ICMP and Stratum measurements with statistical aggregation

**Fields:**
- `icmp_pinger: Option<IcmpPinger>` - ICMP measurement (None if unavailable)
- `stratum_client: Option<StratumV1Client>` - Stratum measurement
- `icmp_tracker: LatencyTracker` - Running statistics for ICMP measurements
- `stratum_tracker: LatencyTracker` - Running statistics for Stratum measurements

**Example:**
```rust
use crate::metrics::MetricsCollector;
use crate::models::ConnectionConfig;

// Create and initialize collector
let mut collector = MetricsCollector::new();
let config = ConnectionConfig {
    pool_address: "us1.stratum.slushpool.com".to_string(),
    port: 3333,
    worker: "user.worker".to_string(),
    password: "password".to_string(),
    protocol: ProtocolVersion::StratumV1,
};

collector.init(&config)?;

// Collect measurements for 60 seconds
let measurements = collector.collect_for_duration(60).await;
println!("Collected {} measurements", measurements.len());

// Get aggregated statistics
let (icmp_min, icmp_avg, icmp_max, icmp_jitter) = collector.icmp_stats();
let (stratum_min, stratum_avg, stratum_max, stratum_jitter) = collector.stratum_stats();
```

### Method: `fn new() -> Self`

**Purpose:** Create empty metrics collector
**Behavior:** Initializes all fields to None or empty trackers; ready for init()
**Example:**
```rust
let collector = MetricsCollector::new();
```

### Method: `fn init(&mut self, config: &ConnectionConfig) -> Result<(), String>`

**Purpose:** Initialize ICMP pinger and Stratum client from connection config
**Arguments:**
- `config: &ConnectionConfig` - Connection settings (address, port, worker, password)

**Returns:**
- `Ok(())` - Initialization complete (both or partial success)
- `Err(msg)` - Fatal error (currently never fails due to graceful degradation)

**Behavior:**
1. Extract pool address from config
2. Attempt to create IcmpPinger - if fails, log warning and continue (ICMP gracefully unavailable)
3. Create StratumV1Client from config
4. Reset tracker statistics (in case of re-init)

**Error Handling:** ICMP errors are logged as warnings but don't halt initialization:
```
"ICMP pinger unavailable: [reason]"
```

**Example:**
```rust
let mut collector = MetricsCollector::new();
match collector.init(&config) {
    Ok(()) => println!("Metrics ready"),
    Err(e) => eprintln!("Init failed: {}", e),
}

// Check what's available
if collector.icmp_pinger.is_some() {
    println!("ICMP measurements enabled");
} else {
    println!("Using Stratum-only measurement");
}
```

### Method: `async fn collect_measurement(&mut self) -> LatencyMeasurement`

**Purpose:** Perform one ICMP ping and one Stratum latency measurement, returning combined result
**Returns:** `LatencyMeasurement` structure with:
- `timestamp: DateTime<Utc>` - Measurement time
- `icmp_ping_ms: Option<f64>` - ICMP round-trip time (None if unavailable)
- `stratum_latency_ms: Option<f64>` - Stratum response time (None if disconnected)
- `connection_active: bool` - Whether Stratum client is connected

**Measurement Sequence:**
1. Attempt ICMP ping (if pinger exists)
   - Success: Add to icmp_tracker, record in measurement
   - Failure: Log warning, record as None
2. Attempt Stratum latency measurement (if client exists and connected)
   - Success: Add to stratum_tracker, record in measurement
   - Failure: Log warning, record as None
3. Check connection status
4. Return LatencyMeasurement with all data

**Example:**
```rust
// Single measurement
let measurement = collector.collect_measurement().await;
println!("ICMP: {:?}ms, Stratum: {:?}ms, Connected: {}",
         measurement.icmp_ping_ms,
         measurement.stratum_latency_ms,
         measurement.connection_active);

// In a loop
for i in 0..10 {
    let measurement = collector.collect_measurement().await;
    if let Some(icmp) = measurement.icmp_ping_ms {
        println!("Sample {}: ICMP {:.1}ms", i + 1, icmp);
    }
}
```

**Error Handling:** Individual measurement failures don't halt collection:
- ICMP warning: `"ICMP ping failed: [reason]"`
- Stratum warning: `"Stratum latency measurement failed: [reason]"`
- Statistics still computed from available data

**Related Modules:**
- [Core Data Models](../modules/01-core-data-models.md) - LatencyMeasurement structure
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - measure_latency() implementation
- [Server Assessment](../modules/25-server-assessment.md) - Processes these measurements

### Method: `pub fn icmp_stats(&self) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>)`

**Purpose:** Get aggregated ICMP statistics from all collected measurements
**Returns:** Tuple of `(min, avg, max, jitter)` in milliseconds
- `Option<f64>` allows None when no measurements exist

**Example:**
```rust
let (min, avg, max, jitter) = collector.icmp_stats();
match avg {
    Some(a) => println!("Average ICMP: {:.1}ms", a),
    None => println!("No ICMP data"),
}
```

**Calculation Details:**
- **min:** Smallest single measurement
- **avg:** Mean of all measurements
- **max:** Largest single measurement
- **jitter:** Standard deviation (variability)

**Returns None When:**
- No ICMP pinger was created (firewall blocked)
- No measurements collected yet (collector just initialized)
- All pings failed

**Related Modules:**
- [Latency Tracker](../modules/20-metrics-collection.md) - LatencyTracker::min/avg/max/jitter() implementations
- [Server Assessment](../modules/25-server-assessment.md) - Uses for server processing time baseline

### Method: `pub fn stratum_stats(&self) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>)`

**Purpose:** Get aggregated Stratum response time statistics
**Returns:** Tuple of `(min, avg, max, jitter)` in milliseconds

**Example:**
```rust
let (min, avg, max, jitter) = collector.stratum_stats();
if let Some(avg_latency) = avg {
    println!("Average Stratum latency: {:.1}ms", avg_latency);
}
```

**Calculation Details:** Same as ICMP stats
- Statistics updated after each `collect_measurement()`
- Can be queried at any time (even mid-collection)

**Returns None When:**
- No measurements collected yet
- Stratum client disconnected/failed all measurements

**PRD Integration:**
These values are used to calculate Server Processing Time:
```
Server Processing Time = Stratum Latency (avg) − ICMP RTT (avg)
```
See PRD Section 3.7 and [Server Assessment](../modules/25-server-assessment.md).

### Method: `async fn collect_for_duration(&mut self, duration_secs: u64) -> Vec<LatencyMeasurement>`

**Purpose:** Collect measurements at 1-second intervals for specified duration
**Arguments:**
- `duration_secs: u64` - Test duration in seconds

**Returns:** Vector of LatencyMeasurement, one per second

**Measurement Schedule:**
- Interval: Exactly 1 second (using `tokio::time::interval`)
- Duration: N seconds produces N measurements
- Timing: First tick starts at ~1 second after call

**Example:**
```rust
// Collect for 60 seconds (typical test)
let measurements = collector.collect_for_duration(60).await;
println!("Collected {} samples", measurements.len()); // Should be ~60

// Process measurements
for measurement in measurements.iter() {
    if let Some(latency) = measurement.stratum_latency_ms {
        println!("Stratum: {:.1}ms at {}", latency, measurement.timestamp);
    }
}
```

**Behavior:**
1. Create 1-second interval timer
2. For each second:
   - Tick the interval (waits for next 1-second mark)
   - Call `collect_measurement()`
   - Add to vector
3. Return all measurements after duration complete

**Duration Precision:**
- 60 seconds usually produces 60-61 measurements (±1 due to timer resolution)
- Each measurement takes ~100-500ms (ICMP + Stratum latency)
- Collection runs continuously (non-blocking async)

**Integration with TestSession:**
This method is called at start of test to gather measurement statistics. The returned vector is stored and used for:
- Dashboard real-time updates
- Event correlation (connecting disconnects to measurement patterns)
- Statistics calculation
- Report generation

**Related Modules:**
- [Core Data Models](../modules/01-core-data-models.md) - TestSession uses this in measurement loop
- [Server Assessment](../modules/25-server-assessment.md) - Processes aggregated measurements

---

### Struct: `LatencyTracker`

**File:** `src-tauri/src/metrics/tracker.rs`
**Purpose:** Maintain rolling statistics from stream of latency measurements

**Fields:**
- `measurements: Vec<f64>` - All measurements collected (in milliseconds)

**Example:**
```rust
use crate::metrics::LatencyTracker;

let mut tracker = LatencyTracker::new();
tracker.add_measurement(45.2);
tracker.add_measurement(47.1);
tracker.add_measurement(44.8);

println!("Min: {:?}ms", tracker.min());    // Some(44.8)
println!("Avg: {:?}ms", tracker.avg());    // Some(45.7)
println!("Max: {:?}ms", tracker.max());    // Some(47.1)
println!("Jitter: {:?}ms", tracker.jitter()); // Some(1.08)
```

### Method: `fn new() -> Self`

**Purpose:** Create empty latency tracker
**Behavior:** Initializes with empty measurements vector
**Example:**
```rust
let tracker = LatencyTracker::new();
```

### Method: `fn add_measurement(&mut self, latency_ms: f64)`

**Purpose:** Add single measurement to tracking
**Arguments:**
- `latency_ms: f64` - Latency value in milliseconds

**Behavior:** Appends to internal measurements vector (no validation or limits)
**Example:**
```rust
tracker.add_measurement(45.3);
tracker.add_measurement(46.1);
tracker.add_measurement(44.9);
```

### Method: `fn min(&self) -> Option<f64>`

**Purpose:** Get minimum latency from all measurements
**Returns:**
- `Some(value)` - Smallest measurement
- `None` - No measurements collected

**Example:**
```rust
if let Some(minimum) = tracker.min() {
    println!("Best latency: {:.1}ms", minimum);
}
```

### Method: `fn max(&self) -> Option<f64>`

**Purpose:** Get maximum latency
**Returns:** `Some(value)` or `None`

### Method: `fn avg(&self) -> Option<f64>`

**Purpose:** Get average (mean) latency
**Returns:**
- `Some(mean)` - Sum / count
- `None` - No measurements

**Example:**
```rust
match tracker.avg() {
    Some(average) => println!("Average: {:.1}ms", average),
    None => println!("No data"),
}
```

### Method: `fn jitter(&self) -> Option<f64>`

**Purpose:** Get jitter (standard deviation) of measurements
**Calculation:**
1. Compute mean of all measurements
2. Calculate variance: sum of (measurement - mean)²  / count
3. Return square root of variance

**Returns:**
- `Some(std_dev)` - Measurement variability
- `None` - Less than 2 measurements (need variance to calculate)

**Interpretation:**
- Low jitter (< 10ms) - Consistent latency, smooth connection
- High jitter (> 50ms) - Variable latency, network instability

**Example:**
```rust
if let Some(jitter) = tracker.jitter() {
    if jitter < 10.0 {
        println!("Excellent consistency");
    } else if jitter > 50.0 {
        println!("High variability detected");
    }
}
```

**PRD Reference:** Jitter threshold values in PRD Section 3.2

---

### Helper Functions

**File:** `src-tauri/src/metrics/mod.rs`

#### Function: `pub async fn ping_host(address: &str) -> Result<f64, String>`

**Purpose:** Generic ping function (placeholder for convenience wrapper)
**Current Status:** Placeholder returning 45.0ms (marked #[allow(dead_code)])
**Note:** Use `IcmpPinger::new_with_port()` for actual measurements with fallback support

#### Function: `pub fn calculate_jitter(measurements: &[f64]) -> f64`

**Purpose:** Calculate jitter (standard deviation) from measurement slice
**Arguments:**
- `measurements: &[f64]` - Array of latency measurements

**Returns:** Standard deviation in same units as input
**Behavior:**
1. Return 0.0 if less than 2 measurements
2. Calculate mean
3. Calculate variance
4. Return square root

**Example:**
```rust
let latencies = vec![45.2, 46.1, 44.9, 45.5];
let jitter = calculate_jitter(&latencies);
println!("Jitter: {:.2}ms", jitter);
```

**Note:** LatencyTracker::jitter() method is preferred for ongoing tracking.

#### Function: `pub fn calculate_packet_loss(total_sent: usize, total_received: usize) -> f64`

**Purpose:** Calculate packet loss percentage
**Arguments:**
- `total_sent: usize` - Total ICMP packets sent
- `total_received: usize` - Successfully received replies

**Returns:** Loss percentage (0.0-100.0)
**Calculation:** (sent - received) / sent × 100

**Example:**
```rust
let loss = calculate_packet_loss(100, 99);
println!("Packet loss: {:.1}%", loss); // 1.0%
```

**Note:** Currently manual tracking required; surge-ping provides per-ping success/failure.

---

## Integration Patterns

### Typical Measurement Workflow

```
┌─────────────────────────────────────┐
│  TestSession::start_test()          │
│  (from Tauri command)               │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│  Create MetricsCollector            │
│  Create StratumV1Client             │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│  collector.init(&config)            │
│  - Create IcmpPinger (graceful)     │
│  - Create Stratum client            │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│  client.connect()                   │
│  - mining.subscribe + authorize     │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│  collect_for_duration(60)           │
│  - 1 second interval loop           │
│  - Each second:                     │
│    • ICMP ping                      │
│    • Stratum measure_latency()      │
│    • Add to LatencyTracker          │
│    • Emit to dashboard              │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│  Get aggregated statistics          │
│  icmp_stats() → (min, avg, max,      │
│  stratum_stats()   jitter)          │
└──────────────┬──────────────────────┘
               │
               ↓
┌─────────────────────────────────────┐
│  ServerAssessment (Module 25)       │
│  - Calculate server processing time │
│  - Detect capabilities              │
│  - Generate quality rating          │
└─────────────────────────────────────┘
```

### Graceful Degradation

If ICMP becomes unavailable:
```
MetricsCollector::init(&config)
  ├─ IcmpPinger::new() fails
  │    └─ Log: "ICMP pinger unavailable: ..."
  ├─ Continue anyway (icmp_pinger = None)
  └─ collect_measurement() still works:
      ├─ ICMP ping: None (skipped)
      └─ Stratum measurement: Some(value) ✓
```

The test continues with Stratum-only metrics. Statistics return None for ICMP but valid values for Stratum.

---

## Implementation Details

### Sequence Number Management

IcmpPinger uses AtomicU16 for sequence tracking:
- Each ping increments sequence by 1
- Allows up to 65535 pings before wrapping to 0
- Thread-safe without locks (minimal performance impact)
- Used by surge-ping for packet identification

### Interval Timing

`collect_for_duration` uses `tokio::time::interval`:
- Creates a timer that ticks at 1-second intervals
- First tick waits ~1 second from start
- Subsequent ticks maintain alignment to wall clock
- Non-blocking (async, doesn't block other tasks)

Example timing:
```
Call at T=0ms
├─ Tick 1: Wait ~1000ms, measure at T=1000ms
├─ Tick 2: Measure at T=2000ms
├─ Tick 3: Measure at T=3000ms
└─ ...
```

### Statistics Calculation

All statistics are computed on-demand from complete measurements vector:
- No incremental updates
- Memory-efficient for typical 60-300 measurement sequences
- Recalculate needed if new measurements added

For time-series analysis (dashboard), measurements are available individually before aggregation.

---

## PRD References

- **Section 3.1**: Stratum V1 protocol (measurement via measure_latency)
- **Section 3.2**: Dual Latency Monitoring
  - ICMP ping via IcmpPinger
  - Stratum latency via MetricsCollector
  - Statistics via LatencyTracker
  - Threshold values (Excellent < 50ms, Good 50-100ms, Acceptable 100-200ms, Poor > 200ms)
  - Jitter thresholds (< 10ms, 10-20ms, 20-50ms, > 50ms)
- **Section 3.7**: Server Processing Time
  - Calculation: `Stratum Latency − ICMP RTT`
  - Thresholds: Excellent < 20ms, Good 20-50ms, Acceptable 50-100ms, Poor > 100ms

## Testing

See: `src-tauri/src/metrics/tests.rs` (38 unit tests) and `tests/metrics_integration.rs` (26 integration tests)

**Unit Test Coverage:**
- IcmpPinger creation and validation
- ICMP ping simulation and timing
- MetricsCollector initialization
- LatencyTracker statistics (min/max/avg/jitter)
- Graceful degradation scenarios
- Helper function calculations

**Integration Test Coverage:**
- End-to-end measurement collection
- Real ICMP pings (if available)
- Real Stratum connection (if pool reachable)
- Statistics aggregation
- Dashboard update message generation

**Test Scenarios:**
- ICMP available/unavailable
- Stratum connected/disconnected
- Single and multiple measurements
- Edge cases (empty trackers, single value, ties)
- Concurrent access patterns

---

## Configuration

Connection settings via `ConnectionConfig` (see [Core Data Models](../modules/01-core-data-models.md)):
- `pool_address: String` - Hostname or IP (used for both ICMP and Stratum)
- `port: u16` - Stratum port only (ICMP uses no port)
- `worker` / `password` - Stratum authentication only

Hard-coded configuration:
- ICMP timeout: 2 seconds (in IcmpPinger)
- Measurement interval: 1 second (in collect_for_duration)
- Payload size: 56 bytes (standard ping)

Future: Move these to ConnectionConfig if different profiles needed.

---

## Performance Notes

- Each measurement cycle takes 100-500ms (ICMP + Stratum latency)
- 1-second interval allows sufficient gap between measurements
- LatencyTracker stores all measurements in memory (60 seconds ≈ 8KB)
- Statistics calculated on-demand (negligible CPU)
- Async non-blocking design (doesn't block dashboard or other operations)

---

## Security Considerations

- ICMP: Requires elevated privileges on Windows (admin run)
- No credentials in measurement process
- Timestamps use Utc (no local time bias)
- No external dependencies beyond surge-ping (minimal attack surface)

---

## Related Modules

- [Core Data Models](../modules/01-core-data-models.md) - LatencyMeasurement, ConnectionConfig
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - measure_latency() implementation
- [Server Assessment](../modules/25-server-assessment.md) - Processes measurements for capability detection and server processing time
- Dashboard (Module 22) - Receives LatencyMeasurement updates for real-time graph

---

## Future Enhancements

- Packet loss tracking (need to collect sequence numbers from failure events)
- Configurable measurement interval (currently hardcoded 1 second)
- Measurement history (sliding window for long-running tests)
- Per-server statistics (if testing multiple pools)
- Integration with connection state for auto-skip when disconnected
- Adaptive TCP vs ICMP switching (detect when ICMP becomes available and switch)
