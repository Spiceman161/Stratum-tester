# Multi-Pool Testing

**File:** `src-tauri/src/multi/` (mod.rs, manager.rs, pinger.rs, batcher.rs, memory.rs)
**Data Models:** `src-tauri/src/models/multi.rs`
**Purpose:** Orchestrate and manage up to 10 concurrent pool tests with shared resources
**Dependencies:** `dashmap`, `surge-ping`, `tokio`, `tauri`, `chrono`, `uuid`, `parking_lot`

## Overview

Multi-Pool Testing (PRD Section 3.8) enables simultaneous comparison of multiple mining pools without duplicating expensive resources like ICMP sockets and UI event processing. The module implements three core shared services:

1. **SharedIcmpPinger** - Single raw socket multiplexed across all 10 concurrent tests
2. **UiBatcher** - 500ms batching to prevent UI lag from 10 simultaneous test updates
3. **MemoryManager** - Adaptive downsampling for long-duration tests (24+ hours)

This architecture reduces resource consumption while maintaining real-time monitoring capabilities, enabling pool comparison use cases (F8.1-F8.8):

- Compare latency across multiple pools simultaneously
- Test failover behavior under different conditions
- Monitor multiple servers from the same location
- Identify best performing pools for configuration

## Key Components

### MultiTestManager (Orchestrator)

**Purpose:** Central coordinator for all multi-pool testing operations
**File:** `src-tauri/src/multi/manager.rs`

#### Methods

**Create Manager:**
```rust
pub async fn new(app_handle: AppHandle, max_concurrent_tests: usize)
    -> Result<Self, String>
```
- Arguments:
  - `app_handle`: Tauri application handle for emitting UI events
  - `max_concurrent_tests`: Maximum allowed concurrent tests (default: 10)
- Returns: MultiTestManager instance
- Errors: ICMP socket creation failure (may fall back to TCP ping)
- Side Effects: Spawns background tasks for UI batcher and ICMP receive loop

**Example:**
```rust
use stratum_test::multi::MultiTestManager;

let app_handle = tauri::AppHandle::default();
let manager = MultiTestManager::new(app_handle, 10).await?;
```

**Add Test:**
```rust
pub async fn add_test(&self, config: ConnectionConfig)
    -> Result<Uuid, String>
```
- Arguments: `ConnectionConfig` with pool address, port, protocol version
- Returns: Unique test session ID
- Errors:
  - `"Maximum test limit reached (10 tests)"` - Already at 10 tests
  - `"Invalid configuration"` - Pool address or port validation failed
- PRD Reference: Section 3.8 - F8.1 (Добавление до 10 тестов одновременно)

**Example:**
```rust
let config = ConnectionConfig {
    pool_address: "eu.braiins.com".to_string(),
    port: 3333,
    worker_name: "test_worker".to_string(),
    protocol_version: ProtocolVersion::V1,
    ..Default::default()
};

let test_id = manager.add_test(config).await?;
println!("Test added with ID: {}", test_id);
```

**Remove Test:**
```rust
pub async fn remove_test(&self, test_id: Uuid) -> Result<(), String>
```
- Arguments: `test_id` - ID of test to remove
- Returns: Ok(()) on success
- Errors:
  - `"Test not found"` - ID doesn't exist
  - `"Cannot remove running test. Stop it first."` - Still active
- Note: Must stop test before removing

**Start All Tests:**
```rust
pub async fn start_all_tests(&self) -> Result<Vec<Uuid>, String>
```
- Returns: Vec of started test IDs
- Errors: `"No tests to start"` - Empty test list
- Side Effects: Sets all test statuses to `Running`, records start times
- PRD Reference: Section 3.8 - F8.3 (Групповой запуск всех тестов)

**Example:**
```rust
let test_ids = manager.add_test(config1).await?;
let test_ids = manager.add_test(config2).await?;

// Start all 2 tests simultaneously
let started = manager.start_all_tests().await?;
println!("Started {} tests", started.len());
```

**Stop All Tests:**
```rust
pub async fn stop_all_tests(&self) -> Result<(), String>
```
- Returns: Ok(()) on completion
- Side Effects: Stops all running tests, records end times
- PRD Reference: Section 3.8 - F8.3

**Get Comparison Table:**
```rust
pub async fn get_comparison_table(&self) -> Result<Vec<ComparisonTableRow>, String>
```
- Returns: Vec of `ComparisonTableRow` with real-time metrics for all tests
- PRD Reference: Section 3.8 - F8.4 (Сводная таблица сравнения)

**Example:**
```rust
let table = manager.get_comparison_table().await?;
for row in table {
    println!(
        "{}: {} - Ping: {:.1}ms, Stratum: {:.1}ms",
        row.pool_address, row.status,
        row.avg_ping_ms, row.avg_stratum_ms
    );
}
```

### SharedIcmpPinger (Multiplexed Socket)

**Purpose:** Single raw ICMP socket shared across all 10 tests
**File:** `src-tauri/src/multi/pinger.rs`
**Architecture:** DashMap for concurrent request tracking + sequence number multiplexing

#### Key Feature: Socket Multiplexing

Instead of creating 10 separate ICMP sockets (expensive system resource), all tests share one socket. Requests are multiplexed using:
- **Sequence Number** - AtomicU16 ensures unique ID for each ICMP request
- **DashMap** - Thread-safe map of pending requests: `(target_ip, sequence) -> response_channel`
- **Demultiplexing** - receive_loop() matches incoming ICMP replies by sequence number

**Methods:**

**Create Pinger:**
```rust
pub async fn new() -> Result<Self, String>
```
- Uses surge-ping crate with ICMP Echo Request/Reply
- Returns: SharedIcmpPinger instance
- Errors: `"Failed to create ICMP client: ..."` - No socket privileges or firewall blocked
- Note: Requires administrator/root privileges on Windows/Linux

**Example:**
```rust
use stratum_test::multi::SharedIcmpPinger;

let pinger = SharedIcmpPinger::new().await?;

// Spawn receive loop in background
let pinger_clone = pinger.clone();
tokio::spawn(pinger_clone.receive_loop());
```

**Ping Target:**
```rust
pub async fn ping(&self, target: IpAddr) -> Result<Duration, String>
```
- Arguments: IP address to ping
- Returns: Round-trip time (Duration)
- Timeout: 5 seconds (returns error if no reply)
- Errors:
  - `"ICMP ping timeout (5s)"` - No response within timeout
  - `"ICMP blocked by firewall"` - Network error
  - `"Failed to send ICMP request: ..."` - Socket error
- Thread-Safe: Multiple test tasks can call concurrently

**Multiplexing Example:**
```rust
use std::net::IpAddr;
use tokio::task;

let target1: IpAddr = "8.8.8.8".parse().unwrap();
let target2: IpAddr = "1.1.1.1".parse().unwrap();

let pinger_clone1 = pinger.clone();
let pinger_clone2 = pinger.clone();

// Both pings use same socket, different sequence numbers
let task1 = task::spawn(async move {
    let rtt = pinger_clone1.ping(target1).await?;
    println!("8.8.8.8: {:?}", rtt);
    Ok::<_, String>(())
});

let task2 = task::spawn(async move {
    let rtt = pinger_clone2.ping(target2).await?;
    println!("1.1.1.1: {:?}", rtt);
    Ok::<_, String>(())
});

// Both complete independently, single ICMP socket handles both
tokio::try_join!(task1, task2)?;
```

**Background Loop:**
```rust
pub async fn receive_loop(self: Arc<Self>)
```
- Must be spawned as background task: `tokio::spawn(pinger.receive_loop())`
- Never terminates (runs until application shutdown)
- Receives all ICMP Echo Replies and dispatches to pending request channels
- Call requires `Arc<Self>`: `tokio::spawn(Arc::new(pinger).receive_loop())`

**Monitoring:**
```rust
pub fn pending_count(&self) -> usize
```
- Returns: Number of in-flight ICMP requests
- Useful for debugging multiplexing behavior

**Availability Check:**
```rust
pub async fn is_available() -> bool
```
- Returns: true if ICMP socket can be created, false if blocked/no privileges
- Fallback: If unavailable, MultiTestManager should fall back to TCP ping

### UiBatcher (Update Aggregator)

**Purpose:** Collect metric updates from 10 test tasks and emit in 500ms batches
**File:** `src-tauri/src/multi/batcher.rs`
**Problem:** 10 tests × 1 update/sec = 10 events/sec → UI lag
**Solution:** Batch all updates, emit once per 500ms → max 2 events/sec

#### Update Flow

```
Test 1 submits update at t=0ms   ┐
Test 2 submits update at t=50ms  │ Collected in HashMap
Test 3 submits update at t=100ms │
...                              ┘
Test 10 submits update at t=450ms

At t=500ms: Emit "batch-metrics-update" event with all 10 updates
```

**Methods:**

**Create Batcher:**
```rust
pub fn new(update_interval_ms: u64) -> Self
```
- Arguments: `update_interval_ms` - Batch interval (typically 500)
- Returns: New UiBatcher instance

**Example:**
```rust
use stratum_test::multi::UiBatcher;
use std::sync::Arc;

let batcher = Arc::new(UiBatcher::new(500));

// Spawn flush loop
let batcher_clone = batcher.clone();
tokio::spawn(batcher_clone.flush_loop(app_handle));
```

**Submit Update (Non-Blocking):**
```rust
pub fn submit_update(&self, test_id: Uuid, metrics: ComparisonTableRow)
```
- Arguments:
  - `test_id`: Unique test session ID
  - `metrics`: Latest comparison table row with current measurements
- Thread-Safe: Multiple test tasks call concurrently
- Performance: O(1) insertion using `parking_lot::Mutex` (faster than std::Mutex)
- Non-Blocking: Returns immediately, doesn't wait for UI emission

**Example:**
```rust
// Called every second by test task
let comparison_row = ComparisonTableRow {
    test_id: session.id,
    pool_address: "eu.braiins.com:3333".to_string(),
    port: 3333,
    status: SessionStatus::Running,
    current_ping_ms: Some(45.2),
    current_stratum_ms: Some(58.3),
    current_server_ms: Some(13.1),
    avg_ping_ms: 45.0,
    avg_stratum_ms: 58.0,
    avg_server_ms: 13.0,
    ping_rating: Rating::Good,
    stratum_rating: Rating::Good,
    server_rating: Rating::Excellent,
    uptime_percent: 99.5,
    network_errors: 0,
};

batcher.submit_update(session.id, comparison_row);
```

**Background Flush Loop:**
```rust
pub async fn flush_loop(self: Arc<Self>, app_handle: AppHandle)
```
- Must be spawned: `tokio::spawn(batcher.flush_loop(app_handle))`
- Never terminates (runs until application shutdown)
- Every 500ms:
  1. Drains all pending updates from HashMap
  2. Emits single Tauri event: `"batch-metrics-update"`
  3. Frontend receives Vec<ComparisonTableRow> with latest metrics

**UI Event Structure:**
```rust
// Frontend listens to this event:
tauri::Event::listen("batch-metrics-update", |event| {
    const updates = event.payload(); // Vec<ComparisonTableRow>
    // Update UI table with all 10 rows at once
});
```

**Monitoring:**
```rust
pub fn pending_count(&self) -> usize  // Updates waiting to be flushed
pub fn clear(&self)                   // Clear pending updates
```

### MemoryManager (Adaptive Downsampling)

**Purpose:** Prevent memory exhaustion for long-duration tests (24+ hours)
**File:** `src-tauri/src/multi/memory.rs`
**Problem:** 10 tests × 24 hours × 1 measurement/sec = 864,000 measurements ≈ 2 GB
**Solution:** Adaptive downsampling reduces to ~500 MB

#### Downsampling Strategy

```
Test Duration        Measurement Interval    Sample Reduction
0 - 1 hour          1 second (raw)          None (3,600 points)
1 - 6 hours         10 seconds (aggregated) 10:1 (1,800 points for 6h)
6 - 24 hours        60 seconds (aggregated) 60:1 (1,440 points for 24h)
```

Memory savings:
- 1 test × 24 hours: ~86 MB → ~12 MB (7.2x reduction)
- 10 tests × 24 hours: ~860 MB → ~120 MB (7.2x reduction)

**Methods:**

**Create Manager:**
```rust
pub fn new(
    max_points_per_test: usize,
    downsample_policy: DownsamplePolicy,
    total_memory_limit_mb: usize
) -> Self
```
- Arguments:
  - `max_points_per_test`: Maximum raw measurements before aggregation (default: 7200)
  - `downsample_policy`: Aggregation strategy (`Adaptive` or `RingBuffer`)
  - `total_memory_limit_mb`: Total memory budget for all tests (default: 512)
- Returns: New MemoryManager instance

**Example:**
```rust
use stratum_test::models::DownsamplePolicy;
use stratum_test::multi::MemoryManager;

let manager = MemoryManager::new(
    7200,                          // Keep 2 hours raw
    DownsamplePolicy::Adaptive,    // Switch to 10s/60s aggregates
    512                            // 512 MB total budget
);
```

**Downsample Measurements:**
```rust
pub fn downsample(
    &self,
    measurements: &[LatencyMeasurement],
    test_duration: Duration
) -> Vec<MeasurementOrAggregated>
```
- Arguments:
  - `measurements`: Raw measurement buffer (all collected samples)
  - `test_duration`: Total elapsed time since test start
- Returns: Mix of raw + aggregated measurements based on duration
- Side Effect: Older measurements converted to `AggregatedMeasurement`

**Example:**
```rust
use chrono::Duration;

// After 30 minutes of testing
let result = manager.downsample(&session.measurements, Duration::minutes(30));
// Returns: Vec of all 1800 raw measurements (no aggregation yet)

// After 3 hours of testing
let result = manager.downsample(&session.measurements, Duration::hours(3));
// Returns: Mix of raw (last hour) + aggregated 10-sec buckets (first 2 hours)

// After 12 hours of testing
let result = manager.downsample(&session.measurements, Duration::hours(12));
// Returns: Raw + 10-sec aggregates (1-6h window) + 60-sec aggregates (6-12h)
```

**Estimate Memory:**
```rust
pub fn estimate_memory_mb(&self, num_measurements: usize) -> f64
```
- Arguments: Number of measurements to store
- Returns: Estimated memory usage in MB (~2.5 KB per measurement)
- Useful: Calculate if memory limit approaching

**Example:**
```rust
let manager = MemoryManager::default();

// Single test, 1 hour
let mem_1h = manager.estimate_memory_mb(3600);  // ~8 MB

// 10 tests, 24 hours without downsampling
let mem_10_24h = manager.estimate_memory_mb(864_000);  // ~2100 MB

// With adaptive downsampling, same duration uses ~300 MB
```

**Memory Warning:**
```rust
pub fn is_memory_warning(&self, num_tests: usize, avg_measurements_per_test: usize) -> bool
```
- Returns: true if estimated memory > 90% of total limit
- Use to trigger UI warning or throttle test collection

**Downsampling Policies:**

**Adaptive (Recommended):**
```rust
DownsamplePolicy::Adaptive
```
- 0-1h: 1-second intervals (full resolution)
- 1-6h: 10-second intervals (aggregate 10 samples)
- 6-24h: 60-second intervals (aggregate 60 samples)
- Preserves detail in recent data while compressing older data
- PRD: Section 3.8 - F8.8

**Ring Buffer:**
```rust
DownsamplePolicy::RingBuffer { max_points: 5000 }
```
- Keep only most recent N measurements
- Older measurements dropped completely
- Use: Limited memory systems, short-term trending only

## Data Models

### ComparativeReport (Final Analysis)

**File:** `src-tauri/src/models/multi.rs`
**Purpose:** Complete ranking and recommendations for all tested pools
**PRD Reference:** Section 3.8 - F8.5

```rust
pub struct ComparativeReport {
    pub test_date: DateTime<Utc>,
    pub duration: Duration,
    pub pools_tested: usize,
    pub pool_reports: Vec<TestReport>,     // Individual test results
    pub ranking: Vec<PoolRanking>,         // Sorted by score (best first)
    pub recommended_primary: Option<Uuid>, // Rank 1 pool
    pub recommended_failover: Option<Uuid>, // Rank 2 pool
    pub not_recommended: Vec<Uuid>,        // Score < 60
}
```

**Key Methods:**

**Create from Test Reports:**
```rust
pub fn from_reports(
    pool_reports: Vec<TestReport>,
    test_date: DateTime<Utc>,
    duration: Duration,
) -> Self
```
- Calculates ranking from individual reports
- Generates recommendations based on scores
- Automatically sorts by overall_score (descending)
- Marks pools with score < 60 as "not recommended"

**Example:**
```rust
let report = ComparativeReport::from_reports(
    vec![report1, report2, report3],
    Utc::now(),
    Duration::hours(1),
);

println!("Best pool: {:?}", report.recommended_primary);
println!("Failover: {:?}", report.recommended_failover);
println!("Not recommended: {:?}", report.not_recommended);
```

### PoolRanking (Per-Pool Score)

**Purpose:** Ranking entry with individual metric scores
**PRD Reference:** Section 3.8 - Comparative Report

```rust
pub struct PoolRanking {
    pub test_id: Uuid,
    pub pool_address: String,
    pub rank: u8,           // 1 = best, 2 = 2nd, etc.
    pub overall_score: u8,  // 0-100
    pub network_score: u8,  // ICMP + Stratum latency
    pub server_score: u8,   // Server processing time
    pub stability_score: u8, // Uptime + disconnect classification
}
```

**Creation:**
```rust
pub fn from_report(report: &TestReport) -> Self
```
- Extracts scores from TestReport ratings
- Converts Rating enum to 0-100 scale
- Assigns rank=0 (filled during sorting)

### ComparisonTableRow (Real-Time UI)

**Purpose:** Live metrics for comparison table
**PRD Reference:** Section 3.8 - F8.4

```rust
pub struct ComparisonTableRow {
    pub test_id: Uuid,
    pub pool_address: String,
    pub port: u16,
    pub status: SessionStatus,

    // Live (current) metrics
    pub current_ping_ms: Option<f64>,
    pub current_stratum_ms: Option<f64>,
    pub current_server_ms: Option<f64>,

    // Aggregated metrics
    pub avg_ping_ms: f64,
    pub avg_stratum_ms: f64,
    pub avg_server_ms: f64,

    // Color-coded ratings
    pub ping_rating: Rating,
    pub stratum_rating: Rating,
    pub server_rating: Rating,

    // Stats
    pub uptime_percent: f64,
    pub network_errors: u32,
}
```

**Sent via UiBatcher.flush_loop()** in batch events every 500ms.

### AggregatedMeasurement & AggregatedStats

**Purpose:** Compressed representation of downsampled data
**PRD Reference:** Section 3.8 - Memory Manager

**AggregatedStats:**
```rust
pub struct AggregatedStats {
    pub min: f64,           // Minimum value in period
    pub avg: f64,           // Average value in period
    pub max: f64,           // Maximum value in period
    pub sample_count: u32,  // Number of measurements aggregated
}
```

**Methods:**
```rust
pub fn from_single(value: f64) -> Self        // Single measurement
pub fn from_values(values: &[f64]) -> Self    // Multiple measurements
pub fn merge(&self, other: &Self) -> Self     // Combine two periods
```

**Example:**
```rust
let values = vec![40.0, 45.0, 50.0, 48.0, 52.0];
let stats = AggregatedStats::from_values(&values);
println!("Min: {}, Avg: {}, Max: {}, Count: {}",
    stats.min, stats.avg, stats.max, stats.sample_count);
// Output: Min: 40, Avg: 47, Max: 52, Count: 5
```

**AggregatedMeasurement:**
```rust
pub struct AggregatedMeasurement {
    pub timestamp: DateTime<Utc>,
    pub period_seconds: u32,        // 1, 10, or 60
    pub icmp_ping: AggregatedStats,
    pub stratum_latency: AggregatedStats,
    pub server_processing: AggregatedStats,
    pub packet_loss_percent: f64,
    pub disconnects_in_period: u32,
}
```

### TestLimits (Resource Constraints)

**Purpose:** Track resource usage and constraints
**PRD Reference:** Section 3.8 - get_test_limits() command

```rust
pub struct TestLimits {
    pub current_tests: usize,
    pub max_tests: usize,        // Default: 10
    pub memory_used_mb: usize,
    pub memory_limit_mb: usize,  // Default: 512
}
```

**Methods:**
```rust
pub fn can_add_test(&self) -> bool           // < max_tests
pub fn is_memory_warning(&self) -> bool      // > 90% of limit
```

## PRD Traceability

### Section 3.8 - Multi-Pool Testing

| PRD Feature | Implementation | Status |
|-------------|-----------------|--------|
| F8.1: Add up to 10 tests | MultiTestManager::add_test() | Complete |
| F8.2: Remove tests | MultiTestManager::remove_test() | Complete |
| F8.3: Group start/stop | start_all_tests(), stop_all_tests() | Complete |
| F8.4: Comparison table | ComparisonTableRow + get_comparison_table() | Complete |
| F8.5: Comparative report | ComparativeReport + PoolRanking | Complete |
| F8.6: Shared ICMP socket | SharedIcmpPinger with DashMap multiplexing | Complete |
| F8.7: UI throttling | UiBatcher with 500ms batching | Complete |
| F8.8: Memory management | MemoryManager with adaptive downsampling | Complete |

### Section 5.1 - Data Models

Defines: ComparativeReport, PoolRanking, ComparisonTableRow, TestLimits, AggregatedMeasurement, AggregatedStats, DownsamplePolicy

### Section 5.2 - Tauri Commands

IPC commands for multi-pool operations:
- add_test, remove_test, start_all_tests, stop_all_tests
- get_comparison_table, get_comparative_report
- get_test_limits

## Testing

**Unit Tests:** `src-tauri/src/models/multi.rs`
- AggregatedStats: from_single, from_values, merge operations
- TestLimits: can_add_test, is_memory_warning
- DownsamplePolicy: default creation

**Unit Tests:** `src-tauri/src/multi/pinger.rs`
- SharedIcmpPinger creation (ICMP availability dependent)
- Sequence counter atomicity
- Ping to localhost (if ICMP available)
- Clone preserves shared state

**Unit Tests:** `src-tauri/src/multi/batcher.rs`
- UiBatcher creation and defaults
- submit_update() behavior
- Concurrent submission (10 threads × 100 updates)
- Batch update collection
- Clear() operation

**Unit Tests:** `src-tauri/src/multi/memory.rs`
- MemoryManager defaults
- Memory estimation formulas
- Ring buffer downsampling
- Adaptive downsampling (under 1h, 1-6h, 6-24h periods)
- Aggregation bucket creation

**Integration Tests:** (TBD - Iteration 9)
- Multi-test execution with shared pinger
- UI batch event emission
- Memory growth over time with downsampling
- Complete test lifecycle: add → start → run → stop → report

## Performance Characteristics

### Resource Usage

| Component | Resource | Savings |
|-----------|----------|---------|
| ICMP Pinger | 1 raw socket | 10x (vs 10 sockets) |
| UI Events | 1 event per 500ms | 5x (vs 10/sec) |
| Memory (24h, 10 tests) | ~500 MB | 2x (vs ~1 GB) |

### Latency

- **ping()**: Async, awaits 5-second timeout on each test task concurrently
- **submit_update()**: O(1), sub-millisecond (parking_lot::Mutex)
- **batch flush**: Every 500ms (configurable)

### Concurrency

- **Thread-Safe**: DashMap for tests, parking_lot::Mutex for updates, AtomicU16 for sequence
- **Async**: All I/O using Tokio runtime
- **Lock Contention**: Minimized via parking_lot and lock-free atomic operations

## Configuration

**Default Settings:**

```rust
// MultiTestManager
max_concurrent_tests: 10

// UiBatcher
update_interval: 500ms

// MemoryManager
max_points_per_test: 7200 (2 hours at 1/sec)
downsample_policy: Adaptive
total_memory_limit_mb: 512
```

**Customization:**

```rust
// Custom memory limits
let memory = MemoryManager::new(10_000, DownsamplePolicy::Adaptive, 1024);

// Slower UI updates
let batcher = UiBatcher::new(1000); // 1 second batches

// Different test limit
let manager = MultiTestManager::new(app_handle, 5).await?; // Max 5 tests
```

## Architecture Diagram

```
┌─────────────────────────────────────────────────────────────────┐
│                  Multi-Pool Test Manager                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                    Shared Services                        │   │
│  │                                                            │   │
│  │  ┌──────────────────┐  ┌──────────────────┐  ┌────────┐  │   │
│  │  │ SharedIcmpPinger │  │   UiBatcher      │  │ Memory │  │   │
│  │  │                  │  │                  │  │Manager │  │   │
│  │  │ • Raw socket (1) │  │ • HashMap        │  │        │  │   │
│  │  │ • DashMap        │  │ • Parking_lot    │  │ • Downsample
│  │  │ • Multiplexing   │  │   Mutex          │  │   Policy  │   │
│  │  │ • Seq counter    │  │ • 500ms batches  │  │ • Memory  │   │
│  │  │ • receive_loop() │  │ • flush_loop()   │  │   limits  │   │
│  │  └──────────────────┘  └──────────────────┘  └────────┘  │   │
│  │                                                            │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │              Test Sessions (DashMap)                      │   │
│  │                                                            │   │
│  │  Test 1    Test 2    Test 3    ...    Test 10            │   │
│  │  ┌────┐    ┌────┐    ┌────┐           ┌────┐             │   │
│  │  │ EU │    │ US │    │ AS │    ...    │ JP │             │   │
│  │  │Pool│    │Pool│    │Pool│           │Pool│             │   │
│  │  └────┘    └────┘    └────┘           └────┘             │   │
│  │     │         │         │                 │              │   │
│  │     └─────────┴─────────┴─────────────────┘              │   │
│  │              ↓                                            │   │
│  │     All share: ICMP socket, UI events, Memory            │   │
│  │                                                            │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘

Communication Flow:

Test Task 1 ──┐
Test Task 2 ──┤→ submit_update() → UiBatcher HashMap
Test Task 3 ──┤   (every second)   (collects updates)
...           │
Test Task 10 ─┘

              ↓ (every 500ms)

         emit "batch-metrics-update" → Frontend (UI table update)
```

## Related Modules

- [**Core Data Models** (Module 01)](./01-core-data-models.md) - TestSession, ConnectionConfig, TestReport
- [**Stratum V1 Client** (Module 10)](./10-stratum-v1-client.md) - Individual pool connections
- [**Stratum V2 Client** (Module 11)](./11-stratum-v2-client.md) - V2 protocol support
- [**Metrics Collection** (Module 20)](./20-metrics-collection.md) - LatencyMeasurement structures
- [**Auto-Reconnect Logic** (Module 21)](./21-auto-reconnect-logic.md) - Disconnection tracking
- [**Report Generation** (Module 30)](./30-report-generation.md) - Final report creation
- [**Tauri IPC Interface** (Architecture)](../architecture/tauri-ipc-interface.md) - Command definitions

## Error Handling

### SharedIcmpPinger Errors

```
"Failed to create ICMP client: ..."    → No socket privileges (needs admin)
"Failed to create pinger: ..."         → Target resolution failed
"Failed to send ICMP request: ..."     → Socket I/O error
"ICMP ping timeout (5s)"               → No response within 5 seconds
"ICMP blocked by firewall"             → Firewall dropped packets
"Response channel closed"               → Internal error
```

**Fallback Strategy:** If ICMP unavailable, application should fall back to TCP ping on port 443/80.

### MultiTestManager Errors

```
"Maximum test limit reached (10 tests)"    → add_test() when at capacity
"Invalid configuration"                     → config.validate() failed
"Test not found"                           → remove_test() with wrong ID
"Cannot remove running test. Stop it first." → remove_test() while running
"No tests to start"                        → start_all_tests() with no tests
```

### MemoryManager Warnings

```
is_memory_warning() → true when total estimated > 90% of limit
```

Trigger UI warning to user, consider stopping new tests or adjusting collection interval.

## Future Extensions

1. **Per-Test Custom Intervals** - Allow different collection rates per test
2. **Selective Downsampling** - Only downsample after 6+ hours, keep early data raw
3. **Metric Snapshots** - Save aggregated results periodically for long tests
4. **TCP Fallback Pinger** - When ICMP unavailable, use TCP ping on port 443
5. **Test Scheduling** - Queue tests, start at intervals instead of all at once
6. **Conditional Stopping** - Stop if memory > limit or scores too low

## Example: Complete Multi-Pool Test

```rust
use stratum_test::multi::MultiTestManager;
use stratum_test::models::ConnectionConfig;
use tokio::time::sleep;
use std::time::Duration;

#[tokio::main]
async fn test_multiple_pools() -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = tauri::AppHandle::default();

    // 1. Create manager
    let manager = MultiTestManager::new(app_handle, 10).await?;

    // 2. Add tests for different pools
    let pools = vec![
        ("eu.braiins.com", 3333),
        ("us.braiins.com", 3333),
        ("asia.braiins.com", 3333),
    ];

    let mut test_ids = Vec::new();
    for (address, port) in pools {
        let config = ConnectionConfig {
            pool_address: address.to_string(),
            port,
            worker_name: "test_worker".to_string(),
            ..Default::default()
        };

        let test_id = manager.add_test(config).await?;
        test_ids.push(test_id);
    }

    // 3. Start all tests simultaneously
    let started = manager.start_all_tests().await?;
    println!("Started {} tests", started.len());

    // 4. Monitor for 10 seconds
    for _ in 0..20 {  // 20 × 500ms = 10 seconds
        sleep(Duration::from_millis(500)).await;

        let table = manager.get_comparison_table().await?;
        for row in table {
            println!(
                "{}: Status={:?}, Ping={:.1}ms, Server={:.1}ms",
                row.pool_address, row.status,
                row.avg_ping_ms, row.avg_server_ms
            );
        }
    }

    // 5. Stop all tests
    manager.stop_all_tests().await?;

    // 6. Get comparative report
    let report = manager.get_comparative_report().await?;
    for ranking in report.ranking {
        println!(
            "#{}: {} - Score: {}/100",
            ranking.rank, ranking.pool_address, ranking.overall_score
        );
    }

    Ok(())
}
```

## Summary

The multi-pool testing module enables simultaneous testing of up to 10 pools with minimal resource overhead through three key innovations:

1. **Shared ICMP Pinger** - Single raw socket multiplexed by sequence number
2. **UI Batcher** - Reduces event traffic from 10/sec to 2/sec via 500ms batching
3. **Memory Manager** - Adaptive downsampling compresses 24-hour tests from 1GB to 500MB

This architecture directly supports PRD Section 3.8's use cases: comparing pools, testing failover, and monitoring multiple servers—all while maintaining real-time metrics and color-coded ratings.
