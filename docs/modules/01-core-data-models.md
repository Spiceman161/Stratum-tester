# Core Data Models

**File:** `src-tauri/src/models/`
**Purpose:** Define all core data structures for StratumTester application including configuration, session state, measurements, events, ratings, and reports.
**Dependencies:**
- `chrono` - DateTime operations
- `serde` - Serialization for Tauri IPC
- `uuid` - Session identification
- `thiserror` - Error handling

## Overview

The data models module establishes the foundational data structures for StratumTester. All models are designed to be serializable for Tauri IPC communication between the Rust backend and JavaScript frontend. The module implements:

1. **Configuration Management** - Validates user-provided pool connection parameters
2. **Session Lifecycle** - Tracks test state from creation through completion
3. **Latency Measurements** - Records network and application-level latency every second
4. **Connection Events** - Logs connection state changes with timestamps
5. **Disconnection Classification** - Implements the 3-type classification algorithm from PRD Section 3.6
6. **Quality Ratings** - Calculates 5-point rating scales for latency, packet loss, jitter, uptime, and server processing
7. **Test Reports** - Aggregates all session data into comprehensive statistics

This module is the single source of truth for data validation and ensures all metrics follow PRD thresholds exactly.

## Key Components

### Model: `ConnectionConfig`

**Purpose:** User-provided configuration for pool connection tests. Implements comprehensive validation per PRD Section 3.3.

**Fields:**
- `pool_address: String` - Hostname or IP (1-253 characters)
- `port: u16` - Port number (1-65535)
- `worker: String` - Worker identifier (1-128 characters, format: wallet.worker or just worker)
- `password: String` - Worker password (default: "x", max 64 chars)
- `protocol: ProtocolVersion` - Either StratumV1 or StratumV2
- `test_duration_secs: u64` - Test length (60-86400 seconds / 1 minute to 24 hours)

**Methods:**
```rust
pub fn validate(&self) -> ModelResult<()>
```
Validates all fields according to PRD Section 3.3. Returns `ModelError` if any field fails validation.

**Example:**
```rust
use crate::models::*;

let config = ConnectionConfig {
    pool_address: "pool.example.com".to_string(),
    port: 3333,
    worker: "wallet.worker1".to_string(),
    password: "password123".to_string(),
    protocol: ProtocolVersion::StratumV1,
    test_duration_secs: 3600,  // 1 hour
};

// Validates before use
config.validate()?;

let session = TestSession::new(config);
```

**Validation Rules:**
- Pool address: Non-empty, max 253 characters (DNS spec)
- Port: Must be > 0 (range 1-65535 enforced by u16)
- Worker: Non-empty, max 128 characters
- Password: Max 64 characters (empty is OK, default is "x")
- Duration: Minimum 60 seconds, maximum 86400 seconds (24 hours)

**Error Handling:**
- `ModelError::InvalidPoolAddress(String)` - Address validation failed
- `ModelError::InvalidPort(u16)` - Port out of range
- `ModelError::InvalidWorker(String)` - Worker name invalid
- `ModelError::InvalidDuration(String)` - Duration outside bounds

**Related Modules:**
- [Stratum Client](../architecture/tauri-ipc-interface.md) - Uses ConnectionConfig for initialization
- [Test Session](01-core-data-models.md#model-testsession) - Wraps config in TestSession

---

### Enum: `ProtocolVersion`

**Purpose:** Select between Stratum V1 (JSON-RPC) and V2 (binary + Noise encryption).

**Variants:**
```rust
StratumV1  // JSON-RPC over plain TCP
StratumV2  // Binary protocol with Noise encryption
```

**Example:**
```rust
let config = ConnectionConfig {
    protocol: ProtocolVersion::StratumV1,
    ..
};

match config.protocol {
    ProtocolVersion::StratumV1 => {
        // Handle V1-specific logic
    }
    ProtocolVersion::StratumV2 => {
        // Handle V2-specific logic with encryption
    }
}
```

**Related Modules:**
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - Iteration 2
- [Stratum V2 Client](../modules/11-stratum-v2-client.md) - Iteration 7

---

### Model: `TestSession`

**Purpose:** Tracks complete test lifecycle from creation through completion. Acts as the primary state container during test execution. Implements state machine: `Running` → `Completed`/`Stopped`/`Failed`.

**Fields:**
- `id: Uuid` - Unique session identifier
- `config: ConnectionConfig` - Test configuration
- `start_time: DateTime<Utc>` - When test started
- `end_time: Option<DateTime<Utc>>` - When test ended (None if running)
- `status: SessionStatus` - Current state (Running, Completed, Stopped, Failed(reason))
- `measurements: Vec<LatencyMeasurement>` - All latency measurements (1 per second)
- `events: Vec<ConnectionEvent>` - All connection events with timestamps
- `last_job_id: Option<String>` - Most recent mining job ID
- `last_job_time: Option<DateTime<Utc>>` - When last mining.notify was received
- `jobs_received: u32` - Total mining jobs count

**Methods:**

```rust
pub fn new(config: ConnectionConfig) -> Self
```
Creates new session in Running state with timestamp and new UUID.

```rust
pub fn add_measurement(&mut self, measurement: LatencyMeasurement)
```
Records a latency measurement (called every second by metrics collector).

```rust
pub fn add_event(&mut self, event: ConnectionEvent)
```
Records a connection event (connect, disconnect, reconnect, job, auth, error).

```rust
pub fn record_job(&mut self, job_id: String)
```
Records receipt of mining.notify from pool. Updates `last_job_id`, `last_job_time`, and increments `jobs_received`.

```rust
pub fn get_current_metrics(&self) -> CurrentMetrics
```
Returns real-time metrics for dashboard display including elapsed time, remaining time, current latencies, connection status, and disconnect count.

```rust
pub fn generate_report(&self) -> ModelResult<TestReport>
```
Generates complete test report with aggregated statistics, ratings, and disconnection analysis. Requires at least one measurement.

**Example:**
```rust
use crate::models::*;

let mut session = TestSession::new(config);

// During test execution (every second)
session.add_measurement(LatencyMeasurement::new(
    Some(45.5),  // ICMP ping
    Some(78.2),  // Stratum latency
    true,        // connected
));

// When job received from pool
session.record_job("job_12345".to_string());

// When disconnected
session.add_event(ConnectionEvent::new(
    EventType::Disconnected {
        classification: DisconnectType::NetworkError {
            error_code: Some(54),
            error_message: "Connection reset".to_string(),
        },
    },
    None,
));

// When test completes
session.complete();

// Generate final report
let report = session.generate_report()?;
```

**State Transitions:**
- `Running` → `Completed` (via `session.complete()` when duration expires)
- `Running` → `Stopped` (via `session.stop()` when user clicks stop button)
- `Running` → `Failed(reason)` (via `session.fail()` on unrecoverable error)

**Related Modules:**
- [Latency Measurement](01-core-data-models.md#model-latencymeasurement) - Added via `add_measurement()`
- [Connection Event](01-core-data-models.md#model-connectionevent) - Added via `add_event()`
- [Test Report](01-core-data-models.md#model-testreport) - Generated via `generate_report()`

---

### Model: `LatencyMeasurement`

**Purpose:** Individual latency measurement taken every second during test execution. Captures both network-level (ICMP) and application-level (Stratum) latency for dual measurement per PRD Section 3.2.

**Fields:**
- `timestamp: DateTime<Utc>` - When measurement was taken
- `icmp_ping_ms: Option<f64>` - ICMP round-trip time in milliseconds (None if ping failed/blocked)
- `stratum_latency_ms: Option<f64>` - Stratum response time in milliseconds (None if disconnected)
- `connection_active: bool` - Whether pool connection is currently active

**Methods:**

```rust
pub fn new(icmp_ping_ms: Option<f64>, stratum_latency_ms: Option<f64>, connection_active: bool) -> Self
```
Creates measurement with current timestamp.

```rust
pub fn server_processing_time(&self) -> Option<f64>
```
Calculates server processing time using formula from PRD Section 3.7:
```
Server Processing Time = Stratum Latency - ICMP RTT
```
Returns None if either measurement is unavailable.

**Example:**
```rust
// Measurement with both ICMP and Stratum latency
let measurement = LatencyMeasurement::new(Some(45.0), Some(78.0), true);

// Server processing time = 78.0 - 45.0 = 33.0 ms
assert_eq!(measurement.server_processing_time(), Some(33.0));

// Measurement during disconnection (no Stratum latency)
let disconnected = LatencyMeasurement::new(Some(45.0), None, false);
assert_eq!(disconnected.server_processing_time(), None);
```

**Error Handling:**
- `server_processing_time()` returns `None` if Stratum latency unavailable
- `server_processing_time()` returns `None` if ICMP latency unavailable
- Negative processing times clamped to 0.0 using `.max(0.0)`

**Related Modules:**
- [Test Session](01-core-data-models.md#model-testsession) - Collects measurements
- [Metrics Module](../modules/20-metrics-collection.md) - Creates measurements (Iteration 3)

---

### Model: `ConnectionEvent` and `EventType`

**Purpose:** Records all significant connection state changes during test. Enables event log for debugging and disconnection classification.

**ConnectionEvent Fields:**
- `timestamp: DateTime<Utc>` - Event timestamp (auto-set to Utc::now())
- `event_type: EventType` - Type of event with variant-specific data
- `details: Option<String>` - Optional human-readable details

**EventType Variants:**

```rust
EventType::Connected
// Connection to pool succeeded
// No additional data

EventType::Disconnected { classification: DisconnectType }
// Connection to pool lost
// Contains DisconnectType for classification

EventType::Reconnecting
// Attempting to reconnect after disconnect
// No additional data

EventType::JobReceived { job_id: String }
// Mining job (mining.notify in V1, job in V2) received from pool
// Contains job_id for tracking

EventType::AuthSuccess
// Authorization successful after subscribing

EventType::AuthFailed
// Authorization failed (wrong worker/password)

EventType::PoolMessage { message: String }
// Message from pool (e.g., "client.reconnect" in V1)
// Contains message text

EventType::Error
// Unspecified error occurred
```

**Example:**
```rust
use crate::models::*;

// Connection event
let connected = ConnectionEvent::new(EventType::Connected, None);

// Job received
let job_event = ConnectionEvent::new(
    EventType::JobReceived {
        job_id: "abc123".to_string(),
    },
    Some("Mining job from pool".to_string()),
);

// Disconnection with classification
let disconnect = ConnectionEvent::new(
    EventType::Disconnected {
        classification: DisconnectType::PoolIdleTimeout {
            idle_duration_sec: 540,
        },
    },
    Some("No jobs for 9 minutes".to_string()),
);
```

**Related Modules:**
- [Disconnection Classification](01-core-data-models.md#enum-disconnecttype) - Used in Disconnected variant
- [Test Session](01-core-data-models.md#model-testsession) - Stores events

---

### Enum: `DisconnectType` and Classification Algorithm

**Purpose:** Classify why disconnection occurred per PRD Section 3.6. Critical distinction: only Network Errors affect quality rating. Pool Idle Timeouts and Pool Requested reconnects are expected behavior.

**Variants:**

```rust
DisconnectType::NetworkError {
    error_code: Option<i32>,        // TCP error code if available
    error_message: String,           // Human-readable error
}
// Connection lost due to network problem. AFFECTS RATING.
// Examples: TCP reset, connection refused, timeout

DisconnectType::PoolIdleTimeout {
    idle_duration_sec: u64,          // Time since last mining.notify
}
// Pool disconnected after ~10 minutes of no shares.
// DOES NOT AFFECT RATING (expected behavior).
// This is why StratumTester doesn't submit shares.

DisconnectType::PoolRequested {
    new_host: Option<String>,        // Reconnect to different host
    new_port: Option<u16>,           // Reconnect port
    wait_time_sec: u32,              // How long to wait
}
// Pool requested reconnection (Stratum V1: client.reconnect).
// DOES NOT AFFECT RATING (planned by pool).

DisconnectType::Unknown
// Cannot determine reason. Treated as NetworkError for rating.
```

**Classification Algorithm (PRD Section 3.6):**

```rust
pub fn classify(
    received_reconnect: bool,                          // Step 1: Did we get reconnect message?
    reconnect_params: Option<(Option<String>, Option<u16>, u32)>,
    time_since_last_job: Option<Duration>,            // Step 2: How long since last job?
    tcp_error: Option<(i32, String)>,                 // Step 3: TCP error present?
) -> Self
```

**Classification Steps (Priority Order):**

1. **Pool Requested Reconnection** (Highest Priority)
   - Check: Did we receive `client.reconnect` (V1) or equivalent message?
   - If yes: Return `PoolRequested` with new connection details
   - Example: Pool updates miners to new address during maintenance

2. **Pool Idle Timeout** (Medium Priority)
   - Check: Time since last `mining.notify` ≥ 8 minutes?
   - If yes: Return `PoolIdleTimeout` with idle duration
   - Reasoning: Pools disconnect idle connections; not our failure

3. **Network Error** (Lower Priority)
   - Check: TCP error available (connection reset, refused, timeout)?
   - If yes: Return `NetworkError` with error code and message
   - Example: TCP RST received, timeout on socket

4. **Unknown** (Default)
   - No information available
   - Treated as network error for rating purposes

**Example:**
```rust
use crate::models::*;
use chrono::Duration;

// Scenario 1: Pool sent reconnect message (V1: client.reconnect)
let disconnect1 = DisconnectType::classify(
    true,  // received_reconnect = true
    Some((Some("new-pool.example.com".to_string()), Some(3333), 10)),
    None,
    None,
);
assert_matches!(disconnect1, DisconnectType::PoolRequested { .. });

// Scenario 2: No jobs for 10 minutes
let disconnect2 = DisconnectType::classify(
    false,  // received_reconnect = false
    None,
    Some(Duration::seconds(600)),  // 10 minutes
    None,
);
assert_matches!(disconnect2, DisconnectType::PoolIdleTimeout { idle_duration_sec: 600 });

// Scenario 3: TCP connection reset
let disconnect3 = DisconnectType::classify(
    false,
    None,
    Some(Duration::seconds(300)),
    Some((54, "Connection reset by peer".to_string())),
);
assert_matches!(disconnect3, DisconnectType::NetworkError { .. });

// Scenario 4: Unknown reason (defaults to error)
let disconnect4 = DisconnectType::classify(false, None, Some(Duration::seconds(300)), None);
assert_matches!(disconnect4, DisconnectType::Unknown);
```

**UI Representation:**

```rust
impl DisconnectType {
    pub fn color(&self) -> &'static str {
        // Network error: red (affects rating)
        // Pool idle: yellow (expected)
        // Pool requested: blue (planned)
    }

    pub fn emoji(&self) -> &'static str {
        // Network error: 🔴
        // Pool idle: 🟡
        // Pool requested: 🔵
    }

    pub fn affects_rating(&self) -> bool {
        // Only NetworkError and Unknown affect rating
        matches!(self,
            DisconnectType::NetworkError { .. } |
            DisconnectType::Unknown
        )
    }
}
```

**Critical Notes:**
- **Pool Idle Timeout is NOT a network quality issue** - StratumTester never submits shares, so ~10 minute timeouts are expected
- **Rating should only penalize Network Errors** - This prevents false negatives in pool quality assessment
- **Unknown defaults to error** - Conservative approach for unknown scenarios

**Related Modules:**
- [Connection Event](01-core-data-models.md#model-connectionevent) - Contains DisconnectType
- [Disconnection Statistics](01-core-data-models.md#model-disconnectstats) - Aggregates disconnect counts

---

### Model: `DisconnectStats`

**Purpose:** Aggregates disconnection counts by type for report generation and display.

**Fields:**
- `network_errors: u32` - Count of network errors (affects rating)
- `pool_idle_timeouts: u32` - Count of pool idle timeouts (expected, doesn't affect rating)
- `pool_requested: u32` - Count of pool-requested reconnects (planned, doesn't affect rating)
- `total: u32` - Total disconnections

**Methods:**

```rust
pub fn rating_affecting_count(&self) -> u32
```
Returns only network errors (the disconnects that impact quality rating).

**Example:**
```rust
let mut stats = DisconnectStats::default();
stats.network_errors = 2;
stats.pool_idle_timeouts = 1;
stats.pool_requested = 0;
stats.total = 3;

// Only 2 network errors affect rating
assert_eq!(stats.rating_affecting_count(), 2);

// Total shows all disconnects
assert_eq!(stats.total, 3);
```

---

### Enum: `Rating`

**Purpose:** Five-point quality rating scale (Excellent, Good, Acceptable, Poor) with conversion functions for all metrics per PRD Section 3.2.

**Variants:**
- `Rating::Excellent` - Highest quality
- `Rating::Good` - Good quality
- `Rating::Acceptable` - Adequate quality
- `Rating::Poor` - Low quality

**Rating Functions (All from PRD Section 3.2 Thresholds):**

```rust
pub fn from_latency(latency_ms: f64) -> Rating
```
- Excellent: < 50ms
- Good: 50-100ms
- Acceptable: 100-200ms
- Poor: > 200ms

```rust
pub fn from_packet_loss(loss_percent: f64) -> Rating
```
- Excellent: 0%
- Good: < 0.5%
- Acceptable: 0.5-1%
- Poor: > 1%

```rust
pub fn from_jitter(jitter_ms: f64) -> Rating
```
- Excellent: < 10ms
- Good: 10-20ms
- Acceptable: 20-50ms
- Poor: > 50ms

```rust
pub fn from_uptime(uptime_percent: f64) -> Rating
```
- Excellent: > 99.9%
- Good: 99-99.9%
- Acceptable: 95-99%
- Poor: < 95%

```rust
pub fn from_server_processing(processing_ms: f64) -> Rating
```
From PRD Section 3.7 (Server Processing Time thresholds):
- Excellent: < 20ms
- Good: 20-50ms
- Acceptable: 50-100ms
- Poor: > 100ms

```rust
pub fn from_score(score: u8) -> Rating
```
Converts overall score (0-100) to rating:
- Excellent: >= 85
- Good: >= 70
- Acceptable: >= 50
- Poor: < 50

**Conversion Methods:**

```rust
pub fn to_score(&self) -> u8
```
Converts rating to numeric score for weighted calculations:
- Excellent → 95
- Good → 75
- Acceptable → 55
- Poor → 25

```rust
pub fn css_class(&self) -> &'static str
```
Returns CSS class name for styling:
- Excellent → "rating-excellent"
- Good → "rating-good"
- Acceptable → "rating-acceptable"
- Poor → "rating-poor"

```rust
pub fn color(&self) -> &'static str
```
Returns hex color code for charts/reports:
- Excellent → "#22c55e" (green)
- Good → "#84cc16" (yellow-green)
- Acceptable → "#eab308" (yellow)
- Poor → "#ef4444" (red)

```rust
pub fn as_str(&self) -> &'static str
```
Human-readable text representation.

**Example:**
```rust
use crate::models::*;

// Measure latency and get rating
let latency_ms = 75.0;
let rating = Rating::from_latency(latency_ms);
assert_eq!(rating, Rating::Good);
assert_eq!(rating.to_score(), 75);
assert_eq!(rating.color(), "#84cc16");

// Calculate weighted overall score
let network_rating = Rating::Excellent;
let stability_rating = Rating::Good;
let packet_loss_rating = Rating::Good;
let jitter_rating = Rating::Excellent;

let overall_score =
    (network_rating.to_score() as f64 * 0.4) +
    (stability_rating.to_score() as f64 * 0.3) +
    (packet_loss_rating.to_score() as f64 * 0.2) +
    (jitter_rating.to_score() as f64 * 0.1);

let overall_rating = Rating::from_score(overall_score as u8);
```

---

### Model: `TestReport`

**Purpose:** Complete test results with all aggregated statistics and ratings. Generated at end of test from session data.

**Fields:**
- `session_id: Uuid` - Reference to test session
- `config: ConnectionConfig` - Test configuration used
- `start_time: DateTime<Utc>` - When test started
- `end_time: DateTime<Utc>` - When test ended
- `icmp_min_ms: f64` - Minimum ICMP latency
- `icmp_avg_ms: f64` - Average ICMP latency
- `icmp_max_ms: f64` - Maximum ICMP latency
- `stratum_min_ms: f64` - Minimum Stratum latency
- `stratum_avg_ms: f64` - Average Stratum latency
- `stratum_max_ms: f64` - Maximum Stratum latency
- `jitter_ms: f64` - Network jitter (standard deviation of ICMP)
- `packet_loss_percent: f64` - Packet loss percentage
- `uptime_percent: f64` - Connection uptime percentage
- `total_jobs_received: u32` - Mining jobs received count
- `disconnect_stats: DisconnectStats` - Breakdown of disconnections by type
- `network_rating: Rating` - Rating based on ICMP latency
- `stability_rating: Rating` - Rating based on uptime
- `overall_rating: Rating` - Weighted overall quality rating
- `overall_score: u8` - Numeric overall score (0-100)

**Methods:**

```rust
pub fn formatted_duration(&self) -> String
```
Returns human-readable duration (e.g., "2h 15m 30s", "45m 30s", "30s").

```rust
pub fn pool_connection_string(&self) -> String
```
Returns connection string for display: `stratum+tcp://pool:port`

**Example:**
```rust
use crate::models::*;

// After test completes
let report = session.generate_report()?;

println!("Test Duration: {}", report.formatted_duration());
println!("Pool: {}", report.pool_connection_string());
println!("ICMP: {:.1}ms (min: {:.1}, max: {:.1})",
    report.icmp_avg_ms, report.icmp_min_ms, report.icmp_max_ms);
println!("Stratum: {:.1}ms (min: {:.1}, max: {:.1})",
    report.stratum_avg_ms, report.stratum_min_ms, report.stratum_max_ms);
println!("Jitter: {:.1}ms", report.jitter_ms);
println!("Packet Loss: {:.2}%", report.packet_loss_percent);
println!("Uptime: {:.2}%", report.uptime_percent);
println!("Jobs Received: {}", report.total_jobs_received);
println!("Network Rating: {}", report.network_rating);
println!("Stability Rating: {}", report.stability_rating);
println!("Overall Rating: {} (Score: {})",
    report.overall_rating, report.overall_score);
println!("Disconnections: {} network errors, {} idle timeouts, {} pool requested",
    report.disconnect_stats.network_errors,
    report.disconnect_stats.pool_idle_timeouts,
    report.disconnect_stats.pool_requested);
```

**Related Modules:**
- [Report Generation](../modules/30-report-generation.md) - Uses TestReport for export (Iteration 6)

---

## Implementation Details

### Session Lifecycle and State Management

TestSession follows a strict state machine:

```
┌─────────────────────────────────────────────┐
│           TestSession Created               │
│          (Status: Running)                  │
│  - Timestamp captured                       │
│  - UUID generated                           │
│  - Empty measurements/events lists          │
└──────────────┬──────────────────────────────┘
               │
       ┌───────┴────────┐
       │                │
    [DURING TEST - Every Second]
    │  ├─ add_measurement()
    │  ├─ add_event() as needed
    │  ├─ record_job() when job received
    │
    └─────────────────┐
                      │
       ┌──────────────┴───────────────┐
       │                              │
   [Test Duration Expires]    [User Clicks Stop]    [Unrecoverable Error]
       │                              │                      │
    complete()                      stop()                fail()
       │                              │                      │
   Status: Completed              Status: Stopped      Status: Failed(reason)
       │                              │                      │
       └──────────────┬───────────────┴──────────────────────┘
                      │
               ┌──────v─────────────┐
               │ generate_report()  │
               │ (Aggregates all    │
               │  statistics)       │
               └────────────────────┘
```

### Measurement Aggregation

The `generate_report()` method performs these calculations:

1. **Latency Statistics:** min, avg, max for both ICMP and Stratum
2. **Jitter:** Standard deviation of ICMP latencies
3. **Packet Loss:** Percentage of measurements with missing ICMP ping
4. **Uptime:** Percentage of measurements with active connection
5. **Disconnection Analysis:** Count and classify all disconnect events
6. **Rating Calculation:** Apply threshold functions for each metric
7. **Overall Score:** Weighted average (40% network, 30% stability, 20% packet loss, 10% jitter)

### Error Model

All fallible operations return `ModelResult<T>` which is `Result<T, ModelError>`:

```rust
#[derive(Error, Debug)]
pub enum ModelError {
    InvalidPoolAddress(String),
    InvalidPort(u16),
    InvalidWorker(String),
    InvalidDuration(String),
    SessionNotActive,
    InsufficientData,
}
```

---

## PRD Reference

- **Section 3.1** - Stratum Client Emulation: Client interface architecture
- **Section 3.2** - Dual Latency Monitoring: Rating thresholds and measurement requirements
- **Section 3.3** - Test Configuration: ConnectionConfig validation rules
- **Section 3.5** - Report Generation: TestReport structure
- **Section 3.6** - Disconnection Classification: DisconnectType classification algorithm
- **Section 3.7** - Pool Server Assessment: Server processing time calculation (Stratum - ICMP)
- **Section 5** - Data Model: Complete data structure definitions
- **Section 5.1** - Entity Details: Field-level specifications

---

## Testing

**Unit Tests Location:** `src-tauri/src/models/` (created in Iteration 1, enhanced per test-builder)

**Key Test Scenarios:**

1. **Configuration Validation**
   - Valid configurations pass
   - Invalid pool addresses rejected
   - Port boundary conditions (0, 1, 65535, 65536)
   - Worker name length limits
   - Duration range validation

2. **Disconnection Classification**
   - Reconnect message → PoolRequested
   - Time since job ≥ 8 min → PoolIdleTimeout
   - TCP error present → NetworkError
   - Unknown → Unknown/defaults to error

3. **Rating Functions**
   - Latency thresholds applied correctly
   - Packet loss boundaries
   - Jitter calculation
   - Uptime percentage ranges
   - Server processing time thresholds

4. **Report Generation**
   - Aggregation of statistics
   - Error when insufficient measurements
   - Weighted overall score calculation

5. **Session State Transitions**
   - Running → Completed
   - Running → Stopped
   - Running → Failed

---

## Configuration

No environment variables for this module. All configuration provided via `ConnectionConfig` struct validated at test start.

**Default Values:**
- `password`: "x" (standard mining pool default)

---

## Serialization

All models implement `Serialize` and `Deserialize` via `serde` for Tauri IPC. Use `#[serde(rename_all = "camelCase")]` for JavaScript interoperability.

**Skipped Fields (not serialized):**
- `TestSession::measurements` - Too large for frequent IPC
- `TestSession::events` - Queried separately via dashboard

---
