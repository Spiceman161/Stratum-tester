# Single-Pool Test Runner

**File:** `src-tauri/src/runner/mod.rs` (337 lines), `src-tauri/src/runner/task.rs` (112 lines)
**Purpose:** Background task execution for single-pool tests with 1-second measurement loop, disconnection handling, and auto-reconnect.
**Iteration:** 2 (Critical Bug Fix)
**Dependencies:**
- [Tokio async runtime](https://tokio.rs) - Task spawning, timers, channel synchronization
- [StratumV1Client](../modules/10-stratum-v1-client.md) - Stratum protocol implementation
- [IcmpPinger](../modules/20-metrics-collection.md) - ICMP latency measurement
- [TestSession, ConnectionEvent](../modules/01-core-data-models.md) - Session state management

## Overview

The runner module fixes a critical MVP bug where the `start_test` Tauri command created a TestSession but never spawned a background task to collect metrics. This caused the application to appear "frozen" in "Reconnecting" status indefinitely.

The runner provides the `run_single_test()` function, which:

1. **Spawns an async task** using `tokio::spawn()` that runs independently from the Tauri command
2. **Initializes clients** (StratumV1Client for protocol, IcmpPinger for ICMP)
3. **Runs a 1-second measurement loop** that collects both ICMP and Stratum latency
4. **Updates the shared TestSession** with measurements and connection events (Mutex-protected)
5. **Handles disconnections** with classification (Network Error vs Pool Idle vs Pool Requested)
6. **Auto-reconnects** using exponential backoff (StratumV1Client.auto_reconnect())
7. **Stops gracefully** when test duration is exceeded or user calls stop_test

The module was architected based on the working `run_test_loop()` in the multi-pool manager (`src-tauri/src/multi/manager.rs` lines 449-538) and adapted for single-pool simplicity.

## Key Components

### Function: `run_single_test`

**Purpose:** Spawn and run a single-pool test in a background Tokio task

**Arguments:**
- `session_id: Uuid` - Unique identifier for this test session
- `config: ConnectionConfig` - Pool address, port, worker, password, protocol, duration
- `sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>` - Shared state containing all test sessions (for thread-safe updates)

**Returns:** `JoinHandle<()>` - Handle to the spawned task that can be aborted via `.abort()`

**Execution Flow:**

```rust
pub async fn run_single_test(
    session_id: Uuid,
    config: ConnectionConfig,
    sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        // Phase 1: Initialize clients
        // Phase 2: Attempt initial connection
        // Phase 3: Main measurement loop (1-second intervals)
        // Phase 4: Handle disconnections and auto-reconnect
        // Phase 5: Cleanup and exit
    })
}
```

**Example Usage:**

```rust
// In Tauri command handler (main.rs):
use crate::runner;

let task_handle = runner::run_single_test(
    session_id,
    config.clone(),
    state.sessions.clone(),
).await;

// Store handle for later cancellation
state.session_tasks.insert(session_id, task_handle);
```

**Error Handling:**

The function does NOT return errors. Instead, it:
- Records Error events in the TestSession for initialization failures
- Continues operation with graceful degradation (e.g., if ICMP unavailable, continues with Stratum-only measurements)
- Logs all errors to tracing for debugging

### Phase 1: Client Initialization

```rust
// Initialize Stratum client (always succeeds)
let mut client = StratumV1Client::new(config.clone());

// Initialize ICMP pinger (may fail if firewall blocks ICMP)
let pinger = match IcmpPinger::new(config.pool_address.clone()) {
    Ok(p) => {
        tracing::info!("ICMP pinger initialized successfully");
        Some(p)
    }
    Err(e) => {
        tracing::warn!("ICMP pinger unavailable: {}. Continuing with Stratum-only measurements.", e);
        None
    }
};
```

**Notes:**
- StratumV1Client is created but NOT connected yet (connection happens in Phase 2)
- IcmpPinger initialization may fail if ICMP is blocked (common on some networks)
- Failure to initialize ICMP is NOT fatal - test continues with Stratum latency only

### Phase 2: Initial Connection Attempt

```rust
match client.connect().await {
    Ok(()) => {
        // Record Connected event
        session.add_event(ConnectionEvent {
            timestamp: Utc::now(),
            event_type: EventType::Connected,
            details: None,
        });
    }
    Err(e) => {
        // Record Error event
        session.add_event(ConnectionEvent {
            timestamp: Utc::now(),
            event_type: EventType::Error,
            details: Some(format!("Initial connection failed: {}", e)),
        });
        // Will attempt auto-reconnect in main loop
    }
}
```

**Key Points:**
- Connection failure is recorded but NOT fatal - auto-reconnect will retry
- Event includes timestamp and optional details for debugging
- Session is locked via Mutex during the short update window

### Phase 3: Main Measurement Loop

**Interval:** Runs every 1 second using `tokio::time::interval(Duration::from_secs(1))`

**Per-Iteration Steps:**

1. **Check session status** - Is it still Running? If not, exit loop
2. **Check duration** - Has test exceeded `config.test_duration_secs`? If so, mark Completed and exit
3. **Collect ICMP ping** - If pinger available, measure round-trip time
4. **Collect Stratum latency** - If connected, call `client.measure_latency()`
5. **Create measurement** - Combine ICMP + Stratum into LatencyMeasurement struct
6. **Update session** - Lock session, add measurement, unlock
7. **Handle disconnection** - If was connected but now disconnected, classify and attempt reconnect
8. **Handle not-connected** - If still not connected, attempt single connection attempt

```rust
loop {
    interval.tick().await;  // Wait until next second

    // Check if should continue
    let should_continue = {
        let sessions_guard = sessions.lock().await;
        sessions_guard
            .get(&session_id)
            .map(|s| s.status == SessionStatus::Running)
            .unwrap_or(false)
    };
    if !should_continue { break; }

    // Check if duration exceeded
    let duration_exceeded = {
        let sessions_guard = sessions.lock().await;
        // ... check elapsed time >= duration
    };
    if duration_exceeded {
        // Mark Completed and exit
    }

    // Collect measurements
    let icmp_ping_ms = if let Some(ref pinger) = pinger {
        pinger.ping().await.ok()
    } else { None };

    let stratum_latency_ms = if was_connected {
        client.measure_latency().await.ok()
    } else { None };

    // Update session
    let measurement = LatencyMeasurement {
        timestamp: Utc::now(),
        icmp_ping_ms,
        stratum_latency_ms,
        connection_active: client.is_connected(),
    };
    session.add_measurement(measurement);
}
```

**Measurement Interval:** The loop runs on 1-second boundaries, ensuring consistent measurement frequency for dashboard updates and report generation.

### Phase 4: Disconnection Handling

**Trigger:** Loop detects that `client.is_connected()` changed from true to false

**Steps:**

1. **Classify disconnect** - Call `task::classify_disconnect()` to determine cause (see Disconnection Classification section)
2. **Record Disconnected event** - Include classification enum
3. **Record Reconnecting event** - Indicate that reconnection is starting
4. **Attempt auto-reconnect** - Call `client.auto_reconnect()` with exponential backoff
   - If successful: Record Connected event
   - If fails: Log error, will retry on next loop iteration
5. **Retry single connection** - If still not connected on next iteration, attempt `client.connect()`

**Critical Detail:** The loop continues running even if disconnected. It will:
- Collect ICMP ping (works even without Stratum connection)
- Skip Stratum measurement (returns None if not connected)
- Attempt reconnection on next iteration

This ensures that even during network outages, the test continues collecting ICMP data.

### Function: `classify_disconnect`

**File:** `src-tauri/src/runner/task.rs`

**Purpose:** Classify disconnection cause per PRD Section 3.6

**Arguments:**
- `sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>` - Shared session state
- `session_id: Uuid` - ID of session that experienced disconnect

**Returns:** `DisconnectType` - One of:
- `PoolIdleTimeout { idle_duration_sec }` - Pool disconnected due to inactivity
- `PoolRequested` - Pool sent client.reconnect message (future enhancement)
- `NetworkError { error_code, error_message }` - Unexpected connection loss
- `Unknown` - Unclassified (fallback)

**Classification Algorithm (PRD Section 3.6):**

```text
if client.reconnect received:
    → PoolRequested (RATED: Does NOT affect stability, planned behavior)
else if time_since_last_job >= 480 seconds (8 minutes):
    → PoolIdleTimeout (RATED: Does NOT affect stability, expected behavior)
else if TCP error detected:
    → NetworkError (RATED: Negatively affects stability)
else:
    → Unknown (treated as NetworkError)
```

**Example:**

```rust
let disconnect_type = task::classify_disconnect(&sessions, session_id).await;
// Returns: DisconnectType::PoolIdleTimeout { idle_duration_sec: 600 }

match disconnect_type {
    DisconnectType::PoolIdleTimeout { idle_duration_sec } => {
        println!("Pool disconnected after {} seconds of inactivity", idle_duration_sec);
        // This is expected - does NOT hurt stability rating
    }
    DisconnectType::NetworkError { error_message, .. } => {
        println!("Network error: {}", error_message);
        // This DOES hurt stability rating
    }
    _ => {}
}
```

**Implementation Details:**

```rust
pub async fn classify_disconnect(
    sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>,
    session_id: Uuid,
) -> DisconnectType {
    let sessions_guard = sessions.lock().await;
    let session = sessions_guard.get(&session_id)?;

    // Check last_job_time (when mining.notify was last received)
    if let Some(last_job_time) = session.last_job_time {
        let idle_duration_sec = (Utc::now() - last_job_time).num_seconds() as u64;

        // PRD Section 3.6: >= 8 minutes (480 seconds) = PoolIdleTimeout
        if idle_duration_sec >= 480 {
            return DisconnectType::PoolIdleTimeout { idle_duration_sec };
        }
    }

    // Default to NetworkError (unknown reason)
    DisconnectType::NetworkError {
        error_code: None,
        error_message: "Connection lost (unknown reason)".to_string(),
    }
}
```

**Future Enhancements (TODO in code):**
- Detect `client.reconnect` message from server (requires StratumV1Client enhancement)
- Capture TCP error codes for more specific error reporting
- Track pool server vs network issues

## Implementation Details

### Thread Safety & Concurrency

The runner uses `Arc<Mutex<HashMap<Uuid, TestSession>>>` to safely share mutable session state across:
- Tauri command threads (reading/modifying session status)
- Runner background task (updating measurements, events)
- UI request handlers (fetching current metrics)

**Pattern:** Mutex is held for the minimum time needed:

```rust
let mut sessions_guard = sessions.lock().await;  // Lock acquired
if let Some(session) = sessions_guard.get_mut(&session_id) {
    session.add_measurement(measurement);          // Quick operation
}
drop(sessions_guard);                             // Lock released explicitly
```

This prevents deadlocks and minimizes contention.

### Measurement Collection

**ICMP Ping:**
- Calls `pinger.ping().await` which uses surge-ping library
- Returns `Result<f64, String>` where f64 is round-trip time in milliseconds
- Failures are logged but don't stop the loop

**Stratum Latency:**
- Calls `client.measure_latency().await` which sends a JSON-RPC message and times the response
- Returns `Result<f64, String>` where f64 is response time in milliseconds
- Only called if `client.is_connected()` is true

**LatencyMeasurement Creation:**

```rust
let measurement = LatencyMeasurement {
    timestamp: Utc::now(),
    icmp_ping_ms,              // Option<f64> - may be None if ICMP blocked
    stratum_latency_ms,        // Option<f64> - may be None if not connected
    connection_active: client.is_connected(),  // bool
};
```

### Graceful Degradation

The runner is designed to continue operating even when components fail:

1. **ICMP unavailable** - Continue collecting Stratum latency only
2. **Stratum connection fails** - Record events, attempt auto-reconnect
3. **Session not found** - Log error, task exits cleanly (no panic)
4. **Non-existent session ID** - Task receives async message but finds no session; exits gracefully

### Duration Timeout

Test stops automatically when elapsed time exceeds `config.test_duration_secs`:

```rust
let elapsed = (Utc::now() - session.start_time).num_seconds();
if elapsed >= config.test_duration_secs as i64 {
    session.status = SessionStatus::Completed;
    session.end_time = Some(Utc::now());
    break;
}
```

Time calculation uses `chrono::DateTime::num_seconds()` for accurate duration measurement.

## PRD Reference

- **Section 3.1 (F1.1-F1.6):** Stratum client initialization and connection lifecycle
- **Section 3.2 (F2.1-F2.5):** Dual latency measurement (ICMP + Stratum) every 1 second
- **Section 3.6 (F6.1-F6.6):** Disconnection classification and auto-reconnect with exponential backoff
  - Network Error: Unexpected TCP disconnection
  - Pool Idle Timeout: No activity for 8+ minutes (expected, does not affect rating)
  - Pool Requested: Server sent client.reconnect (planned, does not affect rating)

## Testing

**File:** `src-tauri/src/runner/tests.rs` (588 lines, 25 test cases)

**Test Coverage:**

### Lifecycle Tests (3 tests)
- `test_run_single_test_spawns_background_task` - Verify JoinHandle is returned and task runs
- `test_run_single_test_respects_duration_limit` - Task completes after duration exceeded
- `test_run_single_test_exits_when_stopped` - Task exits when session status set to Stopped

### Measurement Collection (3 tests)
- `test_measurements_recorded_during_run` - Verify measurements are added to session
- `test_measurement_structure_valid` - Validate measurement fields (timestamp, ICMP, Stratum values)
- `test_one_measurement_per_second` - Verify 1-second interval produces expected count

### Event Recording (3 tests)
- `test_connection_events_recorded` - Events have valid timestamps
- `test_error_event_on_connection_failure` - EventType::Error recorded on initial connection failure
- `test_connection_events_recorded` - Multiple event types are properly recorded

### Session Status Management (1 test)
- `test_session_status_transitions` - Status changes from Running → Completed

### Disconnection Handling (1 test)
- `test_disconnection_event_triggers_classification` - Disconnection events include classification

### ICMP Fallback (1 test)
- `test_icmp_pinger_fallback_when_unavailable` - Task completes even if ICMP fails

### Edge Cases (4 tests)
- `test_zero_duration_test` - Test completes immediately if duration is 0
- `test_very_long_duration_test` - Very long test (1 hour) can be stopped early
- `test_task_with_nonexistent_session_id` - Task handles gracefully
- `test_concurrent_session_access` - Multiple threads accessing session concurrently

### Task Module Tests (`task.rs`, 4 tests)
- `test_classify_idle_timeout` - 10-minute idle classified as PoolIdleTimeout
- `test_classify_network_error` - 1-minute idle classified as NetworkError
- `test_classify_no_jobs_received` - No job received classified as NetworkError
- `test_classify_nonexistent_session` - Non-existent session returns Unknown

**Coverage:** All public functions and major code paths are tested. Tests use mock sessions, fake ICMP responses, and controlled timing.

## Configuration

The runner uses `ConnectionConfig` to determine test behavior:

```rust
pub struct ConnectionConfig {
    pub pool_address: String,           // "pool.example.com"
    pub port: u16,                      // 3333
    pub worker: String,                 // "wallet.worker"
    pub password: String,               // "x" or actual password
    pub protocol: ProtocolVersion,      // StratumV1 or StratumV2
    pub test_duration_secs: u64,        // 60 to 86400 (1 second to 24 hours)
}
```

**Duration Range:** Tests support any duration from 0 seconds (immediate completion for testing) to 86,400 seconds (24 hours).

## Related Modules

- **[Core Data Models (01)](../modules/01-core-data-models.md)** - TestSession, ConnectionEvent, DisconnectType, LatencyMeasurement structures
- **[Stratum V1 Client (10)](../modules/10-stratum-v1-client.md)** - TCP connection, JSON-RPC messaging, measure_latency(), auto_reconnect()
- **[Metrics Collection (20)](../modules/20-metrics-collection.md)** - IcmpPinger for network latency measurement
- **[Auto-Reconnect Logic (21)](../modules/21-auto-reconnect-logic.md)** - Exponential backoff strategy used in disconnection recovery
- **[Tauri IPC Interface](../architecture/tauri-ipc-interface.md)** - How start_test command spawns runner and stores JoinHandle

## Iteration History

**Iteration 2 - Critical Bug Fix:**
- MVP had `start_test` command creating TestSession but never spawning task
- Application appeared frozen in "Reconnecting" status indefinitely
- Runner module created as background task executor based on multi-pool manager pattern
- Moved from blocking/synchronous to async/concurrent architecture

**Future Enhancements:**
- Detect server `client.reconnect` message (requires StratumV1Client enhancement)
- TCP ping fallback when ICMP blocked (Windows privilege workaround)
- Selective UI updates to reduce frontend CPU usage
- Per-measurement error tracking for detailed diagnostics

## Code Quality

- **Logging:** All major events logged via tracing (INFO for lifecycle, WARN for failures, DEBUG for loop details)
- **Error Handling:** No unwrap() calls in production code; all errors logged and handled
- **Concurrency:** Safe Arc<Mutex<>> usage with explicit lock guards
- **Testing:** 25 unit tests covering lifecycle, measurements, events, disconnection, and edge cases
- **Documentation:** Doc comments (///) for public APIs with examples

