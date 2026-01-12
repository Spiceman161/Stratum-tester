# Capabilities Detection and Server-Side Message Handling

**Files:**
- `src-tauri/src/runner/mod.rs` (lines 39-191)
- `src-tauri/src/stratum/v1.rs` (lines 314-342)
- `src-tauri/src/runner/task.rs` (lines 83-130)
- `src-tauri/src/models/event.rs` (lines 66-79)
- `src-tauri/src/logging/jargon.rs`

**Purpose:** Active and passive detection of Stratum V1 protocol capabilities, server-side message handling, and enhanced disconnect classification with pool-requested reconnect priority.

**Dependencies:**
- `serde_json` - JSON parsing for Stratum V1 messages
- `tokio` - Async task spawning for jobs listener
- `chrono` - Timestamp tracking for events
- `crate::models::{ProtocolCapabilities, StratumV1Capabilities, EventType, DisconnectType}`
- `crate::logging` - Russian jargon formatting and UI event emission

---

## Overview

This module implements PRD Section 3.7 (Pool Server Assessment) requirements for comprehensive protocol capability detection and server-side message handling. It combines two detection strategies:

1. **Active Capabilities Testing** - Proactively sending test requests during connection initialization
2. **Passive Capabilities Detection** - Observing server-initiated messages during normal operation

Additionally, this module implements proper handling of server-side Stratum V1 messages (`client.reconnect`, `client.show_message`, `client.get_version`) and enhances disconnect classification with pool-requested reconnect priority.

### Architecture Context

Within the system, capabilities detection serves as a bridge between protocol implementation and server assessment:

```
Stratum V1 Client (connect)
         ↓
Active Capabilities Detection (perform_capabilities_detection)
         ↓
Jobs Listener Task (spawn_jobs_listener)
         ↓
Passive Detection (observe_stratum_message) + Server-Side Messages
         ↓
TestSession (capabilities updated dynamically)
         ↓
Disconnect Classification (classify_disconnect with priority)
         ↓
TestReport (server assessment with full capabilities)
```

This enables accurate server assessment reports that distinguish between basic pool implementations and feature-rich pools with extended Stratum V1 support.

---

## Key Components

### Function: `perform_capabilities_detection()`

**Purpose:** Actively test Stratum V1 extensions by sending probe requests after successful connection.

**Location:** `src-tauri/src/runner/mod.rs` lines 137-191

**Signature:**
```rust
async fn perform_capabilities_detection(
    client: &mut StratumV1Client,
    session_id: Uuid,
    sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>,
)
```

**Parameters:**
- `client: &mut StratumV1Client` - Connected Stratum client (after authorize)
- `session_id: Uuid` - Session identifier for updating capabilities
- `sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>` - Shared sessions map

**Behavior:**

The function probes for four Stratum V1 extensions in sequence:

1. **client.get_version** - Request pool server version
   - Send: `{"id": N, "method": "client.get_version", "params": []}`
   - If successful: Set `client_get_version = true` and store server software version
   - Used for: Server software identification in reports

2. **mining.suggest_difficulty** - Test client difficulty suggestion
   - Send: `{"id": N, "method": "mining.suggest_difficulty", "params": [1.0]}`
   - If no error: Set `mining_suggest_difficulty = true`
   - Used for: Vardiff capability detection

3. **mining.suggest_target** (NEW - PRD Section 3.7)
   - Send: `{"id": N, "method": "mining.suggest_target", "params": ["00000000ffff0000..."]}`
   - Uses valid 256-bit hex target (difficulty ~1)
   - If no error: Set `mining_suggest_target = true`
   - Used for: Advanced difficulty control detection

4. **mining.extranonce.subscribe** - Test extranonce subscription
   - Send: `{"id": N, "method": "mining.extranonce.subscribe", "params": []}`
   - If no error: Set `mining_set_extranonce = true`
   - Used for: Extranonce change support detection

**Error Handling:**

All probe requests use `if let Ok(_) = client.send_rpc(...)` pattern:
- Success: Update corresponding capability flag to `true`
- Failure: Silently ignore (pool doesn't support this extension)
- No logging of failures (expected for unsupported methods)

**Example Usage:**

```rust
// After successful connection in run_single_test
let mut client = StratumV1Client::new(config);
client.connect().await?;

// Active detection
perform_capabilities_detection(&mut client, session_id, &sessions).await;

// Now session.capabilities contains detected extensions
let guard = sessions.lock().await;
if let Some(session) = guard.get(&session_id) {
    if let ProtocolCapabilities::V1(caps) = &session.capabilities {
        println!("mining.suggest_target: {}", caps.mining_suggest_target);
        println!("Server software: {:?}", session.server_software);
    }
}
```

**PRD Reference:** Section 3.7, F7.2 - "Определение поддерживаемых Stratum extensions"

**Related Modules:**
- [Stratum V1 Client](10-stratum-v1-client.md) - Provides `send_rpc()` method
- [Server Assessment](25-server-assessment.md) - Uses detected capabilities in reports

---

### Function: `spawn_jobs_listener()`

**Purpose:** Spawn async task to listen for server-initiated Stratum messages and handle server-side commands.

**Location:** `src-tauri/src/runner/mod.rs` lines 39-135

**Signature:**
```rust
fn spawn_jobs_listener(
    mut rx: mpsc::UnboundedReceiver<Value>,
    session_id: Uuid,
    sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>,
    app_handle: AppHandle,
)
```

**Parameters:**
- `rx: mpsc::UnboundedReceiver<Value>` - Channel receiver for Stratum notifications
- `session_id: Uuid` - Session identifier for event tracking
- `sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>` - Shared sessions map
- `app_handle: AppHandle` - Tauri handle for UI event emission

**Behavior:**

Spawns a tokio task that continuously processes incoming Stratum notifications:

```rust
tokio::spawn(async move {
    while let Some(msg) = rx.recv().await {
        if let Some(method) = msg.get("method").and_then(|m| m.as_str()) {
            // Update capabilities (passive detection)
            session.observe_stratum_message(method);

            match method {
                "mining.notify" => { /* handle job */ }
                "client.reconnect" => { /* handle reconnect */ }
                "client.show_message" => { /* handle message */ }
                _ => {}
            }
        }
    }
});
```

**Handled Messages:**

#### 1. mining.notify (Lines 55-65)

**Purpose:** Track job reception and update last_job_time for idle timeout detection.

**Format:**
```json
{
  "method": "mining.notify",
  "params": ["job_id", "prev_hash", "coinbase1", "coinbase2", "merkle_branches", "version", "nbits", "ntime", true],
  "id": null
}
```

**Actions:**
- Increment `session.jobs_received` counter
- Update `session.last_job_time = Some(Utc::now())`
- Log debug message every 10 jobs
- Passive detection: Sets `mining_notify = true` (always supported)

**Usage:** The `last_job_time` is critical for Pool Idle Timeout classification (PRD Section 3.6).

#### 2. client.reconnect (Lines 67-106) - NEW

**Purpose:** Handle pool-requested reconnection with graceful parameters.

**Format:**
```json
{
  "method": "client.reconnect",
  "params": ["new.pool.com", 3333, 10],
  "id": null
}
```

**Parameters:**
- `params[0]`: New hostname (optional, null = same pool)
- `params[1]`: New port (optional, null = same port)
- `params[2]`: Wait time in seconds before reconnecting (required, default 10)

**Actions:**
1. Parse parameters from message
2. Create `PoolRequestedReconnect` event with extracted data
3. Add event to session history
4. Log reconnect request with details
5. Emit UI log event with Russian jargon formatting

**Example Event:**
```rust
ConnectionEvent {
    timestamp: Utc::now(),
    event_type: EventType::PoolRequestedReconnect {
        new_host: Some("eu2.pool.com".to_string()),
        new_port: Some(3333),
        wait_time_sec: 10,
    },
    details: None,
}
```

**Passive Detection:** Sets `client_reconnect = true`

**PRD Reference:** Section 3.6, F6.2 - "Обработка команды `client.reconnect` от пула"

#### 3. client.show_message (Lines 107-128) - NEW

**Purpose:** Display informational messages from pool to user.

**Format:**
```json
{
  "method": "client.show_message",
  "params": ["Pool maintenance scheduled at 14:00 UTC"],
  "id": null
}
```

**Actions:**
1. Extract message text from `params[0]`
2. Log message at info level
3. Create `PoolMessage` event
4. Add event to session history
5. Emit UI log event for display

**Example Event:**
```rust
ConnectionEvent {
    timestamp: Utc::now(),
    event_type: EventType::PoolMessage {
        message: "Pool maintenance scheduled at 14:00 UTC".to_string(),
    },
    details: None,
}
```

**Passive Detection:** Sets `client_show_message = true`

**Usage:** Allows pools to notify miners about maintenance, updates, or issues.

**Passive Detection Flow:**

All methods trigger `session.observe_stratum_message(method)` which calls:

```rust
// In TestSession
pub fn observe_stratum_message(&mut self, method: &str) {
    if let ProtocolCapabilities::V1(ref mut caps) = self.capabilities {
        caps.observe_message(method);
    }
}
```

This automatically updates the corresponding capability flag in `StratumV1Capabilities`.

**Related Modules:**
- [Event Logging System](06-logging-system.md) - Provides `format_event()` and `emit_log()`
- [Core Data Models](01-core-data-models.md) - EventType, ConnectionEvent structures

---

### Event Type: `PoolRequestedReconnect`

**Purpose:** New event type for tracking pool-initiated reconnections.

**Location:** `src-tauri/src/models/event.rs` lines 66-79

**Definition:**
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EventType {
    // ... existing variants ...

    /// Pool requested reconnection (from client.reconnect message)
    /// This is added as a separate event before Disconnected event
    PoolRequestedReconnect {
        /// New hostname to connect to (if specified)
        new_host: Option<String>,
        /// New port to connect to (if specified)
        new_port: Option<u16>,
        /// Wait time before reconnecting
        wait_time_sec: u32,
    },

    // ... other variants ...
}
```

**Fields:**
- `new_host: Option<String>` - Target pool hostname (None = same pool)
- `new_port: Option<u16>` - Target port (None = same port)
- `wait_time_sec: u32` - Delay before reconnection (pool-specified)

**Serialization Example:**
```json
{
  "type": "poolRequestedReconnect",
  "timestamp": "2025-01-11T14:23:45Z",
  "newHost": "eu2.pool.com",
  "newPort": 3333,
  "waitTimeSec": 10,
  "details": null
}
```

**Usage in Disconnect Classification:**

The presence of a `PoolRequestedReconnect` event in the last 5 events takes **priority** in disconnect classification (see below).

**Russian Jargon Formatting:**

Added to `src-tauri/src/logging/jargon.rs`:

```rust
EventType::PoolRequestedReconnect { new_host, new_port, wait_time_sec } => {
    let target = match (new_host, new_port) {
        (Some(h), Some(p)) => format!(" на {}:{}", h, p),
        _ => " на тот же пул".to_string(),
    };
    format!("Пул запросил переподключение{} (ждём {} сек)", target, wait_time_sec)
}
```

**Output:** "Пул запросил переподключение на eu2.pool.com:3333 (ждём 10 сек)"

---

### Enhancement: Disconnect Classification Priority

**Purpose:** Ensure `PoolRequestedReconnect` events correctly classify disconnects as planned reconnections.

**Location:** `src-tauri/src/runner/task.rs` lines 83-130

**Algorithm Update:**

```text
Priority Order:
1. PoolRequested (if client.reconnect received in last 5 events) → HIGHEST PRIORITY
2. PoolIdleTimeout (if idle >= 8 minutes)
3. NetworkError (default)
```

**Implementation:**

```rust
pub async fn classify_disconnect(
    sessions: &Arc<Mutex<HashMap<Uuid, TestSession>>>,
    session_id: Uuid,
) -> DisconnectType {
    let sessions_guard = sessions.lock().await;
    let session = sessions_guard.get(&session_id)?;

    // STEP 1: Check for PoolRequestedReconnect event (HIGHEST PRIORITY)
    let has_reconnect_request = session.events.iter().rev().take(5).any(|e| {
        matches!(e.event_type, EventType::PoolRequestedReconnect { .. })
    });

    if has_reconnect_request {
        // Extract parameters from the most recent event
        if let Some(event) = session.events.iter().rev().find(|e| {
            matches!(e.event_type, EventType::PoolRequestedReconnect { .. })
        }) {
            if let EventType::PoolRequestedReconnect { new_host, new_port, wait_time_sec } = &event.event_type {
                return DisconnectType::PoolRequested {
                    hostname: new_host.clone(),
                    port: *new_port,
                    wait_time_sec: *wait_time_sec,
                };
            }
        }
    }

    // STEP 2: Check for Pool Idle Timeout (time since last job >= 8 minutes)
    if let Some(last_job) = session.last_job_time {
        let idle_duration = (Utc::now() - last_job).num_seconds() as u64;
        if idle_duration >= 480 {
            return DisconnectType::PoolIdleTimeout { idle_duration_sec: idle_duration };
        }
    }

    // STEP 3: Default to NetworkError
    DisconnectType::NetworkError {
        error_code: None,
        error_message: "Connection lost".to_string(),
    }
}
```

**Key Changes:**

1. **Priority Logic:** `PoolRequestedReconnect` check happens FIRST, before idle timeout check
2. **Event Window:** Checks last 5 events (not time-based) to handle edge cases
3. **Parameter Extraction:** Pulls reconnect parameters from event for detailed classification

**Why Priority Matters:**

Without priority, a pool that sends `client.reconnect` after 10+ minutes of idle time would be misclassified as `PoolIdleTimeout` instead of the correct `PoolRequested`. This would lose the reconnection parameters (new host/port).

**Example Scenario:**

```
Timeline:
00:00 - Connected
00:30 - Last mining.notify
10:00 - Pool sends client.reconnect (params: ["eu2.pool.com", 3333, 10])
10:00 - Connection closes
10:00 - classify_disconnect() called

Without priority:
  idle_duration = 9m30s >= 8m → classified as PoolIdleTimeout ❌

With priority (NEW):
  PoolRequestedReconnect in last 5 events → classified as PoolRequested ✅
  Parameters: eu2.pool.com:3333, wait 10s
```

**PRD Reference:** Section 3.6, F6.2 - "Pool Requested Reconnect takes priority in classification"

**Related Modules:**
- [Auto-Reconnect Logic](21-auto-reconnect-logic.md) - Uses DisconnectType for reconnection strategy
- [Core Data Models](01-core-data-models.md) - DisconnectType enum definition

---

### Reader Task: `client.get_version` Response Handling

**Purpose:** Respond to pool's version request to enable version detection.

**Location:** `src-tauri/src/stratum/v1.rs` lines 319-336

**Background:**

Some pools send `client.get_version` as a **request** (with `id` field) expecting a response. This is different from a notification.

**Request Format:**
```json
{
  "id": 123,
  "method": "client.get_version",
  "params": []
}
```

**Expected Response:**
```json
{
  "id": 123,
  "result": "StratumTester/1.0",
  "error": null
}
```

**Implementation:**

Added to the reader task in `StratumV1Client`:

```rust
// In reader task loop
if method == "client.get_version" {
    if let Some(id) = val.get("id") {
        let response = json!({
            "id": id,
            "result": "StratumTester/1.0",
            "error": null
        });

        let response_str = serde_json::to_string(&response).unwrap_or_default();
        tracing::debug!("Responding to client.get_version with: {}", response_str);

        // Send response via writer
        let mut writer_guard = writer_for_reader.lock().await;
        let _ = writer_guard.write_all(format!("{}\n", response_str).as_bytes()).await;
        let _ = writer_guard.flush().await;

        // Continue processing (also send to jobs listener for passive detection)
    }
}
```

**Behavior:**

1. Check if message has `method: "client.get_version"` AND `id` field (request, not notification)
2. Construct JSON-RPC response with same `id`
3. Send response back to pool via TCP writer
4. Continue normal processing (send to jobs listener for capability tracking)

**Why This Matters:**

- Pools like NiceHash and some Stratum V2 proxies use this for client identification
- Without response, pool may disconnect or log warnings
- With response, we enable `client_get_version` passive detection

**PRD Reference:** Section 3.7, F7.4 - "Получение информации о софте пула"

---

## Capabilities Tracked

### Stratum V1 Capabilities (Complete List)

From `src-tauri/src/models/server.rs`:

```rust
pub struct StratumV1Capabilities {
    // Core methods (always true)
    pub mining_subscribe: bool,      // Basic pool connection
    pub mining_authorize: bool,      // Worker authentication
    pub mining_notify: bool,         // Job distribution (server→client)

    // Extensions (detected during session)
    pub mining_set_difficulty: bool,      // Vardiff support (passive)
    pub mining_set_extranonce: bool,      // Extranonce change (active)
    pub mining_suggest_difficulty: bool,  // Client suggest difficulty (active)
    pub mining_suggest_target: bool,      // Client suggest target (active) - NEW
    pub client_reconnect: bool,           // Graceful reconnection (passive)
    pub client_get_version: bool,         // Version request (active + passive)
    pub client_show_message: bool,        // Pool messages (passive)
}
```

**Detection Methods:**

| Capability | Detection | Method |
|------------|-----------|--------|
| mining_subscribe | Core | Always true |
| mining_authorize | Core | Always true |
| mining_notify | Passive | Received from pool |
| mining_set_difficulty | Passive | Pool sends during vardiff |
| mining_set_extranonce | Active | Test `mining.extranonce.subscribe` |
| mining_suggest_difficulty | Active | Test `mining.suggest_difficulty` |
| **mining_suggest_target** | **Active** | **Test `mining.suggest_target`** (NEW) |
| client_reconnect | Passive | Pool sends when requesting reconnect |
| client_get_version | Both | Test + respond to pool request |
| client_show_message | Passive | Pool sends messages |

**Active Tests Summary:**

```rust
// Performed in perform_capabilities_detection()
1. client.get_version      → client_get_version
2. mining.suggest_difficulty → mining_suggest_difficulty
3. mining.suggest_target     → mining_suggest_target (NEW)
4. mining.extranonce.subscribe → mining_set_extranonce
```

---

## Integration with TestSession

### Capability Observation

**Method:** `TestSession::observe_stratum_message()`

```rust
// In TestSession
pub fn observe_stratum_message(&mut self, method: &str) {
    if let ProtocolCapabilities::V1(ref mut caps) = self.capabilities {
        caps.observe_message(method);
    }
}
```

**Called By:**
- `spawn_jobs_listener()` for every received message
- Automatically updates capability flags based on method name

**Example Flow:**

```
Pool sends: {"method": "mining.set_difficulty", "params": [4096]}
     ↓
spawn_jobs_listener receives message
     ↓
session.observe_stratum_message("mining.set_difficulty")
     ↓
caps.mining_set_difficulty = true
```

### Server Software Detection

**Method:** `TestSession::set_server_software()`

```rust
// In TestSession
pub fn set_server_software(&mut self, software: String) {
    self.server_software = Some(software);
}
```

**Called By:**
- `perform_capabilities_detection()` after successful `client.get_version` response

**Example Values:**
- "StratumProxy/1.0"
- "ckpool/0.9.6"
- "NiceHash/2.0"

---

## Integration with TestReport

### Server Assessment Generation

The detected capabilities are included in the `ServerAssessment` structure:

```rust
// In TestSession::generate_report()
let assessment = ServerAssessment::from_measurements(
    self.config.protocol,
    &icmp_values,
    &stratum_values,
    self.capabilities.clone(),  // Includes all detected capabilities
    self.server_software.clone(), // Includes detected server software
);
```

### Report Display

**HTML Report Section:**

```html
<div class="capabilities-section">
    <h4>Stratum V1 Extensions</h4>
    <ul>
        <li>mining.subscribe ✓ (Core)</li>
        <li>mining.authorize ✓ (Core)</li>
        <li>mining.notify ✓ (Core)</li>
        <li>mining.set_difficulty ✓</li>
        <li>mining.set_extranonce ✗</li>
        <li>mining.suggest_difficulty ✓</li>
        <li>mining.suggest_target ✓ (NEW)</li>
        <li>client.reconnect ✓</li>
        <li>client.get_version ✓</li>
        <li>client.show_message ✗</li>
    </ul>

    <div class="server-info">
        <span class="label">Server Software:</span>
        <span class="value">ckpool/0.9.6</span>
    </div>
</div>
```

**Color Coding:**
- ✓ (Green) - Supported capability
- ✗ (Gray) - Not supported

**Related Modules:**
- [Report Generation](30-report-generation.md) - HTML/PDF export with capabilities display
- [Server Assessment](25-server-assessment.md) - ServerAssessment structure

---

## Implementation Details

### Active Detection Sequence

**Timing:** Called once after successful `connect()` and `authorize()` in `run_single_test()`:

```rust
// In run_single_test (src-tauri/src/runner/mod.rs)
let mut client = StratumV1Client::new(config);
client.connect().await?;  // Subscribe + Authorize

// Active detection (happens once)
perform_capabilities_detection(&mut client, session_id, &sessions).await;

// Start jobs listener (passive detection ongoing)
spawn_jobs_listener(rx, session_id, sessions.clone(), app_handle.clone());

// Start measurement loop
loop {
    client.measure_latency().await?;
    // ...
}
```

**Duration:** ~200-500ms for all 4 probe requests (depends on pool latency)

### Passive Detection Continuous Flow

**Lifetime:** Runs for entire test duration until disconnect

```
[Jobs Listener Task]
      ↓
while let Some(msg) = rx.recv().await
      ↓
Extract method from msg["method"]
      ↓
session.observe_stratum_message(method)
      ↓
Update capabilities dynamically
```

### Error Handling Philosophy

**Active Detection:**
- Silently ignore failures (expected for unsupported methods)
- No user-visible errors
- Only log successes at info level

**Passive Detection:**
- All messages logged at debug level
- Important messages (reconnect, show_message) logged at info level
- Malformed messages ignored (invalid JSON, missing fields)

### Concurrency Safety

**Sessions Mutex:**
- All capability updates acquire `sessions.lock().await`
- Brief lock duration (only updating boolean flags)
- No risk of deadlock (single lock acquisition)

**Jobs Listener Task:**
- Independent tokio task, no blocking
- Channel receiver automatically terminates when sender dropped
- Safe cleanup on disconnect

---

## Testing

See: `src-tauri/tests/capabilities_detection_tests.rs` (created by test-builder agent)

**Test Coverage:**

### Active Detection Tests
- ✓ Test all 4 probe requests with mock responses
- ✓ Verify capability flags set correctly
- ✓ Test unsupported methods (errors ignored)
- ✓ Test server software extraction from `client.get_version`
- ✓ Test invalid responses (malformed JSON)

### Passive Detection Tests
- ✓ Test `mining.notify` updates `jobs_received` and `last_job_time`
- ✓ Test `client.reconnect` creates `PoolRequestedReconnect` event
- ✓ Test `client.show_message` creates `PoolMessage` event
- ✓ Test passive capability flag updates

### Disconnect Classification Tests
- ✓ Test `PoolRequestedReconnect` priority over idle timeout
- ✓ Test idle timeout classification (>= 8 minutes)
- ✓ Test network error default classification
- ✓ Test event window (last 5 events)

### Integration Tests
- ✓ Test full connection → detection → disconnect → classification flow
- ✓ Test active + passive detection interaction
- ✓ Test capabilities in generated reports

**Test Patterns:**

```rust
#[tokio::test]
async fn test_mining_suggest_target_detection() {
    let config = create_test_config();
    let mut client = StratumV1Client::new(config);

    // Mock successful mining.suggest_target response
    mock_pool_response(&client, json!({"id": 1, "result": true, "error": null}));

    let sessions = Arc::new(Mutex::new(HashMap::new()));
    let session_id = Uuid::new_v4();
    sessions.lock().await.insert(session_id, TestSession::new(config));

    perform_capabilities_detection(&mut client, session_id, &sessions).await;

    let guard = sessions.lock().await;
    if let Some(session) = guard.get(&session_id) {
        if let ProtocolCapabilities::V1(caps) = &session.capabilities {
            assert!(caps.mining_suggest_target, "mining.suggest_target should be detected");
        }
    }
}
```

---

## PRD Reference

- **Section 3.7** - Pool Server Assessment complete specification
  - F7.1: Server Processing Time calculation (separate module)
  - **F7.2: Определение поддерживаемых Stratum extensions** (THIS MODULE)
  - F7.3: Отображение версии протокола (implemented)
  - **F7.4: Получение информации о софте пула** (THIS MODULE)
  - F7.5: Оценка производительности сервера (separate module)
  - F7.6: Отображение в отчёте (Report Generation module)

- **Section 3.6** - Disconnection Classification
  - **F6.2: Обработка команды `client.reconnect` от пула** (THIS MODULE)
  - F6.3: Определение Pool Idle Timeout по времени (classification priority)
  - **Enhanced: PoolRequestedReconnect event priority** (THIS MODULE)

---

## Configuration

No user configuration needed. All capability detection is automatic.

**Detection Parameters (Hardcoded):**

```rust
// Active detection probe values
const TEST_DIFFICULTY: f64 = 1.0;  // mining.suggest_difficulty
const TEST_TARGET: &str = "00000000ffff0000000000000000000000000000000000000000000000000000";  // mining.suggest_target
const CLIENT_VERSION: &str = "StratumTester/1.0";  // client.get_version response

// Passive detection
const EVENT_WINDOW_SIZE: usize = 5;  // Events to check for PoolRequestedReconnect
```

---

## Common Patterns

### Accessing Detected Capabilities

```rust
use crate::models::{ProtocolCapabilities, TestSession};

let session: TestSession = /* ... */;

if let ProtocolCapabilities::V1(caps) = &session.capabilities {
    if caps.mining_suggest_target {
        println!("Pool supports target suggestion");
    }

    if caps.client_reconnect {
        println!("Pool supports graceful reconnect");
    }

    if let Some(software) = &session.server_software {
        println!("Pool software: {}", software);
    }
}
```

### Checking for Specific Capability

```rust
// In report generation
let supports_advanced_difficulty = match &session.capabilities {
    ProtocolCapabilities::V1(caps) => {
        caps.mining_suggest_difficulty || caps.mining_suggest_target
    }
    _ => false,
};

if supports_advanced_difficulty {
    println!("Pool supports client-side difficulty control");
}
```

### Handling Pool Reconnect Event

```rust
// In UI event handler
if let EventType::PoolRequestedReconnect { new_host, new_port, wait_time_sec } = &event.event_type {
    let target = match (new_host, new_port) {
        (Some(h), Some(p)) => format!("{}:{}", h, p),
        _ => "same pool".to_string(),
    };

    display_notification(
        format!("Pool requested reconnect to {} in {}s", target, wait_time_sec)
    );
}
```

---

## Related Modules

- **[Stratum V1 Client (Module 10)](10-stratum-v1-client.md)** - Provides `send_rpc()`, `connect()`, reader task
- **[Server Assessment (Module 25)](25-server-assessment.md)** - Uses capabilities in ServerAssessment
- **[Core Data Models (Module 01)](01-core-data-models.md)** - ProtocolCapabilities, EventType, DisconnectType
- **[Auto-Reconnect Logic (Module 21)](21-auto-reconnect-logic.md)** - Uses enhanced disconnect classification
- **[Event Logging System (Module 06)](06-logging-system.md)** - Russian jargon formatting for new events
- **[Report Generation (Module 30)](30-report-generation.md)** - Displays capabilities in HTML/PDF reports

---

## Summary

Module 41 provides comprehensive Stratum V1 capabilities detection through:

✅ **Active Testing** - 4 probe requests (`client.get_version`, `mining.suggest_difficulty`, `mining.suggest_target`, `mining.extranonce.subscribe`)
✅ **Passive Detection** - Continuous observation of server messages (`mining.notify`, `client.reconnect`, `client.show_message`, etc.)
✅ **Server-Side Message Handling** - Proper responses to `client.get_version` requests
✅ **Pool Reconnect Support** - New `PoolRequestedReconnect` event type with parameters
✅ **Enhanced Disconnect Classification** - Priority-based algorithm with pool-requested reconnects taking precedence
✅ **Server Software Identification** - Extraction and storage of pool software version
✅ **Comprehensive Reporting** - All capabilities displayed in HTML/PDF reports with color coding

The implementation follows PRD Section 3.7 specifications and enables accurate pool server assessment by distinguishing between basic pool implementations and feature-rich pools with extended Stratum V1 support.

**Key Innovation:** The priority-based disconnect classification ensures that pool-initiated reconnections (via `client.reconnect`) are never misclassified as idle timeouts, even when they occur after long idle periods. This prevents loss of reconnection parameters (new host/port) and ensures accurate reporting.
