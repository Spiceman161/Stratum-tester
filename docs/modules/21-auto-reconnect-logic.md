# Auto-Reconnect Logic

**File:** `src-tauri/src/stratum/v1.rs` (StratumV1Client)
**Purpose:** Automatic reconnection with exponential backoff and disconnection type classification
**Dependencies:**
- `chrono` - DateTime/Utc for time tracking
- `tokio::time` - Async delays for backoff strategy
- `crate::models::{ConnectionConfig, DisconnectType, CurrentMetrics}`

## Overview

Iteration 5 implements robust automatic reconnection logic when the Stratum connection is lost. The module distinguishes between three types of disconnections (Network Error, Pool Idle Timeout, Pool Requested) and applies appropriate recovery strategies. This is critical because StratumTester doesn't submit shares, causing pools to disconnect idle workers after ~10 minutes—an expected behavior that must not negatively impact connection quality ratings.

The auto-reconnect implementation includes:
- **Exponential backoff** strategy (1s → 2s → 4s → 8s → max 60s) to avoid hammering the server
- **Pool-initiated reconnection** detection via `client.reconnect` command (PRD Section 3.6)
- **Disconnection classification** algorithm to correctly identify error types
- **Real-time UI feedback** with countdown timers and reconnection status
- **Duration tracking** for offline periods between disconnection and successful reconnection

## Key Components

### Method: `StratumV1Client::auto_reconnect()`

**Purpose:** Main async loop that handles automatic reconnection with exponential backoff

**Signature:**
```rust
pub async fn auto_reconnect(&mut self) -> Result<(), String>
```

**Behavior:**
- Loops while `should_reconnect` flag is true
- Calculates exponential backoff delay for each attempt
- Attempts connection with exponentially increasing waits
- Resets counters on successful reconnection
- Tracks offline duration for report generation

**Returns:**
- `Ok(())` - Connection restored successfully
- `Err(String)` - Reconnection cancelled by user or max retries exceeded

**Example:**
```rust
// In test runner loop (pseudo-code)
let client = StratumV1Client::new(config);
match client.auto_reconnect().await {
    Ok(()) => {
        tracing::info!("Connection restored");
        // Resume latency measurements
    }
    Err(e) => {
        tracing::error!("Auto-reconnect failed: {}", e);
        // Gracefully end test session
    }
}
```

**Flow:**
```
1. while should_reconnect {
2.   delay = get_reconnect_delay()  // Exponential backoff
3.   log reconnection attempt + delay
4.   await tokio::time::sleep(delay)
5.   match connect() {
6.     Ok => reset attempt counter, return Ok(())
7.     Err => increment attempt counter, continue loop
8.   }
9. }
10. return Err("Reconnection cancelled")
```

**Error Handling:**
- Connection error: Logged as warning, attempt counter incremented
- Attempt cap: If attempts > 10, capped at 10 (prevents overflow)
- User cancellation: `should_reconnect = false` breaks loop immediately

**Related Modules:**
- [Stratum V1 Client](10-stratum-v1-client.md) - Uses `connect()` method for TCP handshake
- [Core Data Models](01-core-data-models.md) - DisconnectType classification

### Method: `StratumV1Client::get_reconnect_delay()`

**Purpose:** Calculate exponential backoff delay based on attempt number

**Signature:**
```rust
fn get_reconnect_delay(&self) -> Duration
```

**Parameters:** None (uses internal `reconnect_attempts` counter)

**Returns:** `Duration` - Delay in seconds before next connection attempt

**Algorithm:**
```
base_delay = 1 second
max_delay = 60 seconds
delay = base_delay × 2^(attempts)  // Exponential growth
return min(delay, max_delay)       // Cap at 60s
```

**Backoff Progression:**
- Attempt 0: 1 second
- Attempt 1: 2 seconds
- Attempt 2: 4 seconds
- Attempt 3: 8 seconds
- Attempt 4: 16 seconds
- Attempt 5: 32 seconds
- Attempt 6+: 60 seconds (capped)

**Example:**
```rust
let mut client = StratumV1Client::new(config);

// Simulate reconnection attempts
for i in 0..8 {
    client.reconnect_attempts = i;
    let delay = client.get_reconnect_delay();
    println!("Attempt {}: {} second delay", i, delay.as_secs());
}
// Output:
// Attempt 0: 1 second delay
// Attempt 1: 2 second delay
// Attempt 2: 4 second delay
// Attempt 3: 8 second delay
// Attempt 4: 16 second delay
// Attempt 5: 32 second delay
// Attempt 6: 60 second delay (capped)
// Attempt 7: 60 second delay (capped)
```

**Rationale:**
- Linear backoff would hammer server too quickly
- Exponential backoff gives server time to recover from issues
- 60-second cap prevents excessive delays while avoiding server abuse
- PRD Section 3.6 specifies "1s → 2s → 4s → 8s → max 60s"

**Error Handling:** None - pure calculation, cannot fail

### Method: `StratumV1Client::handle_client_reconnect()`

**Purpose:** Detect and parse pool-initiated reconnection command (`client.reconnect`)

**Signature:**
```rust
pub fn handle_client_reconnect(&self, message: &Value) -> Option<(Option<String>, Option<u16>, u32)>
```

**Parameters:**
- `message: &Value` - Parsed JSON-RPC message from server

**Returns:**
- `Some((hostname, port, wait_time))` - Reconnect command detected with parameters
- `None` - Message is not a `client.reconnect` command

**Reconnection Command Format (Stratum V1 spec):**
```json
{
  "method": "client.reconnect",
  "params": [
    "new.pool.hostname",  // Optional: new target (or null for same)
    3333,                 // Optional: new port (or null for same)
    10                    // Required: wait time in seconds before reconnect
  ]
}
```

**Example:**
```rust
use serde_json::json;

let message = json!({
    "method": "client.reconnect",
    "params": ["eu2.pool.com", 3333, 15]
});

if let Some((host, port, wait_time)) = client.handle_client_reconnect(&message) {
    println!("Pool requested reconnect: {}:{}, wait {}s",
        host.unwrap_or_else(|| "same".to_string()),
        port.unwrap_or(3333),
        wait_time);
}

// Example with nulls (reconnect to same pool):
let message_same = json!({
    "method": "client.reconnect",
    "params": [null, null, 10]
});

if let Some((host, port, wait_time)) = client.handle_client_reconnect(&message_same) {
    // host = None, port = None, wait_time = 10
}
```

**Parsing Logic:**
1. Check `message["method"]` == "client.reconnect"
2. Extract `params` as array
3. Parse `params[0]` as optional string (hostname)
4. Parse `params[1]` as optional u64 → u16 (port)
5. Parse `params[2]` as u64 → u32, default 10 (wait_time)
6. Log the reconnection request

**Classification:** When this command is received within 5 seconds of a disconnect event, the disconnection is classified as `DisconnectType::PoolRequested` (Blue indicator 🔵 in UI)

**Related Modules:**
- [Core Data Models](01-core-data-models.md) - DisconnectType enum

### Method: `StratumV1Client::stop_reconnect()`

**Purpose:** Gracefully stop the auto-reconnect loop (called when user stops test)

**Signature:**
```rust
pub fn stop_reconnect(&mut self)
```

**Parameters:** None

**Returns:** None

**Behavior:**
- Sets `should_reconnect = false`
- Causes `auto_reconnect()` loop to exit with `Err("Reconnection cancelled")`
- Allows test runner to clean up resources

**Example:**
```rust
let mut client = StratumV1Client::new(config);

// In test runner
tokio::spawn({
    let mut client = client.clone();
    async move {
        let _ = client.auto_reconnect().await;
    }
});

// When user stops test
client.stop_reconnect();
```

### State Field: `last_disconnect_time`

**Purpose:** Track when disconnection occurred for duration_offline_ms calculation

**Type:** `Option<DateTime<Utc>>`

**Initialization:** `None` at client creation

**Usage:**
1. Set when `disconnect()` is called: `self.last_disconnect_time = Some(Utc::now())`
2. Read in `auto_reconnect()` to calculate offline duration
3. Cleared on successful reconnection: `self.last_disconnect_time = None`

**Calculation:**
```rust
if let Some(disconnect_time) = self.last_disconnect_time {
    let duration_offline = Utc::now() - disconnect_time;
    let duration_ms = duration_offline.num_milliseconds() as f64;
    tracing::info!("Offline for {:.1} seconds", duration_ms / 1000.0);
}
```

### State Field: `reconnect_attempts`

**Purpose:** Track current reconnection attempt number for exponential backoff

**Type:** `u32`

**Initialization:** 0

**Updates:**
- Incremented on failed connection attempt
- Reset to 0 on successful reconnection
- Capped at 10 (prevents overflow in backoff calculation)

**Used by:** `get_reconnect_delay()` to calculate exponential backoff

### State Field: `should_reconnect`

**Purpose:** Control flag for auto-reconnect loop

**Type:** `bool`

**Initialization:** `true`

**Usage:**
- Loop condition: `while self.should_reconnect { ... }`
- Set to `false` by `stop_reconnect()` method
- Allows clean exit from reconnection attempts when user stops test

## Disconnection Classification (PRD Section 3.6)

The module integrates with the disconnection classification algorithm to determine why a connection was lost:

### Classification Algorithm

```
On disconnection event:
  1. Was client.reconnect received in last 5 seconds?
     → YES: Classify as "Pool Requested" (🔵 Blue)
     → Record: hostname, port, wait_time

  2. Is time since last mining.notify ≥ 8 minutes?
     → YES: Classify as "Pool Idle Timeout" (🟡 Yellow)
     → Expected behavior - no impact on rating

  3. Was TCP error detected?
     → YES: Classify as "Network Error" (🔴 Red)
     → Record: error code and message

  4. DEFAULT: Classify as "Network Error (Unknown)" (🔴 Red)
```

### DisconnectType Enum (from models/event.rs)

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DisconnectType {
    NetworkError { error_code: Option<String> },
    PoolIdleTimeout { time_since_last_job_sec: u64 },
    PoolRequested { hostname: Option<String>, port: Option<u16>, wait_time_sec: u32 },
    Unknown,
}
```

### UI Display

Each disconnect type is displayed with emoji indicators:
- 🔴 **Network Error** - Red badge, affects quality rating
- 🟡 **Pool Idle Timeout** - Yellow badge, expected behavior (no rating impact)
- 🔵 **Pool Requested** - Blue badge, planned reconnection (no rating impact)

## Frontend Integration (CurrentMetrics)

The reconnection status is exposed to the frontend via `CurrentMetrics` struct with these fields (PRD Section 3.6):

```rust
pub struct CurrentMetrics {
    // ... other fields ...

    /// Is reconnection currently in progress?
    pub reconnecting: bool,

    /// Current reconnection attempt number (1-based)
    pub reconnect_attempt: Option<u32>,

    /// Seconds until next reconnection attempt
    pub reconnect_countdown_secs: Option<u32>,

    /// Type of last disconnect (for emoji display)
    pub last_disconnect_type: Option<DisconnectType>,
}
```

### Dashboard Display Updates

In `src/scripts/main.js`, the `updateMetrics()` function displays reconnection status:

```javascript
function updateMetrics(metrics) {
    // Update reconnection status display
    if (metrics.reconnecting) {
        statusElement.textContent =
            `Reconnecting (Attempt ${metrics.reconnectAttempt}) - ${metrics.reconnectCountdownSecs}s`;
        statusElement.classList.add('reconnecting');
    } else if (metrics.connectionActive) {
        statusElement.textContent = 'Connected';
        statusElement.classList.add('connected');
    } else {
        statusElement.textContent = 'Disconnected';
        statusElement.classList.add('disconnected');
    }

    // Display disconnect type with emoji
    if (metrics.lastDisconnectType) {
        const emoji = getEmojiForType(metrics.lastDisconnectType);
        disconnectLog.innerHTML +=
            `<div>${emoji} Disconnected at ${new Date().toLocaleTimeString()}</div>`;
    }
}
```

## Report Integration (DisconnectEvent)

The `build_disconnect_log()` method in TestSession creates detailed disconnect records:

```rust
pub struct DisconnectEvent {
    pub timestamp: DateTime<Utc>,
    pub disconnect_type: DisconnectType,
    pub duration_offline_ms: u64,
    pub time_since_last_job_sec: u64,
}
```

### Duration Calculation

```rust
fn build_disconnect_log(&self) -> Vec<DisconnectEvent> {
    let mut disconnect_log = Vec::new();

    for (index, event) in self.events.iter().enumerate() {
        if let EventType::Disconnected { classification } = &event.event_type {
            // Find next Connected or Reconnecting event
            let duration_offline_ms = self.events
                .iter()
                .skip(index + 1)
                .find(|e| matches!(e.event_type, EventType::Connected | EventType::Reconnecting))
                .map(|reconnect_event| {
                    (reconnect_event.timestamp - event.timestamp).num_milliseconds() as u64
                })
                .unwrap_or(0);

            disconnect_log.push(DisconnectEvent::new(
                event.timestamp,
                classification.clone(),
                duration_offline_ms,  // Minutes/seconds offline before reconnect
                time_since_last_job_sec,
            ));
        }
    }

    disconnect_log
}
```

This produces entries like:
- Disconnected at 14:23:45 - 🔴 Network Error - offline 23 seconds
- Disconnected at 15:47:12 - 🟡 Pool Idle Timeout - offline 4 seconds
- Disconnected at 16:15:33 - 🔵 Pool Requested (eu2.pool.com:3333) - offline 8 seconds

## Implementation Details

### Async Execution

The auto-reconnect logic runs asynchronously in the test runner (main.rs):

```rust
// In the test runner task
tokio::spawn({
    let mut stratum_client = stratum_client.clone();
    async move {
        if let Err(e) = stratum_client.auto_reconnect().await {
            tracing::error!("Auto-reconnect failed: {}", e);
        }
    }
});
```

The test runner must also handle:
1. Pausing latency measurements during disconnection
2. Updating UI with reconnection countdown
3. Detecting reconnection success and resuming measurements
4. Recording the duration_offline for report

### Reconnect Delay Calculation Safety

The exponential backoff uses safe arithmetic to prevent overflow:

```rust
let delay = base_delay_secs * (2u64.pow(self.reconnect_attempts));
let capped_delay = delay.min(max_delay_secs);  // Use min() to cap
Duration::from_secs(capped_delay)
```

The attempt counter is capped at 10 to prevent excessive power calculations.

### Pool Reconnection Flow

When a pool sends `client.reconnect` command:

1. **Detection:** Message parsed by `handle_client_reconnect()`
2. **Logging:** Reconnection request logged with target and wait_time
3. **Classification:** Event classified as `PoolRequested` (no rating impact)
4. **Disconnect:** Current connection is closed via `disconnect()`
5. **Optional Reconnect:** If hostname/port specified, update config and reconnect to new pool
6. **Delay:** Wait for pool-specified wait_time before attempting connection
7. **Resume:** On successful connection, resume normal operation

## Testing

See: `src-tauri/src/stratum/tests.rs`

Key test scenarios for auto-reconnect:
- Exponential backoff progression (1s → 2s → 4s → ...)
- Exponential backoff capping at 60 seconds
- Reconnect attempt counter increments and resets
- Pool-initiated reconnect command parsing with various parameters
- Pool idle timeout classification (≥8 minutes since last job)
- Network error classification (TCP error)
- Duration_offline_ms calculation from event timestamps
- Frontend metrics field updates during reconnection

## Configuration

Auto-reconnect behavior is controlled by these constants in `v1.rs`:

```rust
const BASE_BACKOFF_SECS: u64 = 1;           // Initial delay
const MAX_BACKOFF_SECS: u64 = 60;           // Maximum delay cap
const POOL_IDLE_TIMEOUT_SECS: u64 = 480;    // 8 minutes threshold
const CLIENT_RECONNECT_WINDOW: Duration = Duration::from_secs(5);  // Detection window
const RECONNECT_ATTEMPT_CAP: u32 = 10;      // Prevent overflow
```

## Error Scenarios

### TCP Connection Error During Reconnect
```
1. TCP error detected (e.g., "Connection refused")
2. Logged as warning with error details
3. Attempt counter incremented
4. Exponential backoff applied
5. Retry after delay
```

### Pool Idle Timeout
```
1. 8+ minutes elapsed since last mining.notify
2. Classified as expected behavior
3. Event marked with 🟡 yellow indicator
4. Does NOT decrement connection quality rating
5. Pool reconnection completes quickly (usually < 1 second)
```

### User Stops Test During Reconnection
```
1. stop_reconnect() called
2. should_reconnect flag set to false
3. auto_reconnect() loop exits
4. Returns Err("Reconnection cancelled")
5. Test runner performs cleanup
```

## PRD Reference

- **Section 3.1 (F1.5):** "Автоматический реконнект при разрыве соединения" (Automatic reconnect on disconnection)
- **Section 3.6 (F6.1-F6.6):** Full disconnection classification and auto-reconnect specification
  - F6.1: Classification by type
  - F6.2: client.reconnect handling
  - F6.3: Pool idle timeout detection
  - F6.4: Per-type counters
  - F6.5: Expected timeouts don't affect rating
  - F6.6: UI display with emoji codes

## Related Modules

- [**Stratum V1 Client (Module 10)**](10-stratum-v1-client.md) - Underlying connection management, `connect()` and `disconnect()` methods
- [**Core Data Models (Module 01)**](01-core-data-models.md) - DisconnectType, DisconnectEvent, DisconnectStats, CurrentMetrics structures
- [**Real-time Dashboard (Module 26)**](26-real-time-dashboard.md) - Frontend display of reconnection status with emoji indicators
- [**Report Generation (Module 30)**](30-report-generation.md) - Disconnect log display in HTML/PDF reports with duration tracking

## Summary

Module 21 provides a production-ready auto-reconnect mechanism that:
- ✅ Implements exponential backoff (1s → 60s) per PRD Section 3.6
- ✅ Detects pool-initiated reconnects via `client.reconnect` command
- ✅ Classifies disconnections by type (Network Error, Pool Idle, Pool Requested)
- ✅ Tracks offline duration for report generation
- ✅ Provides real-time UI feedback with countdown timers
- ✅ Distinguishes between expected timeouts (no rating impact) and true network errors
- ✅ Integrates with existing Stratum V1 client lifecycle

The implementation follows PRD Section 3.6 specifications and enables StratumTester to accurately diagnose pool connection quality despite the inherent limitation that idle workers are disconnected after ~10 minutes.
