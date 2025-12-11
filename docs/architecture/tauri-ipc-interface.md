# Tauri IPC Interface Architecture

**File:** `src-tauri/src/main.rs`
**Purpose:** Define the Rust backend ↔ JavaScript frontend communication layer through Tauri's IPC (Inter-Process Communication) commands.
**Dependencies:**
- `tauri` - IPC framework
- `models` - Data structures for serialization

## Overview

The Tauri IPC interface is the primary contract between the Rust backend and JavaScript frontend. All Tauri commands follow these principles:

1. **Serialization:** All arguments and return values use `serde` with `camelCase` for JavaScript compatibility
2. **Async:** All commands are async, processed by Tokio runtime in backend
3. **Error Propagation:** Errors serialized as `Result<T, String>` for frontend error handling
4. **State Management:** AppState stores active sessions via thread-safe Arc<Mutex<>> for concurrent access
5. **UUID Tracking:** Sessions identified by UUID for reliable session management across IPC calls

This architecture enables real-time frontend updates while maintaining a robust backend state machine.

## Application State

### AppState

**Purpose:** Shared state container managed by Tauri, accessible to all commands via dependency injection.

```rust
struct AppState {
    sessions: Arc<Mutex<HashMap<Uuid, TestSession>>>,
}
```

**Design:**
- `Arc<Mutex<>>` allows multiple commands to access sessions concurrently
- `HashMap<Uuid, TestSession>` enables O(1) session lookup by ID
- Mutex serializes access to prevent concurrent modification
- All mutations happen on backend; frontend gets read-only copies

**Thread Safety:** Tokio async runtime allows multiple commands to be processed concurrently. Mutex ensures only one command can modify sessions at a time.

---

## IPC Commands

All commands follow signature pattern:
```rust
#[tauri::command]
async fn command_name(
    args: ArgumentType,
    state: tauri::State<'_, AppState>,
) -> Result<ReturnType, String> { ... }
```

### Command: `start_test`

**Signature:**
```rust
async fn start_test(
    config: ConnectionConfig,
    state: tauri::State<'_, AppState>,
) -> Result<String, String>
```

**Purpose:** Initialize new test session. Creates session in Running state and returns session ID.

**Arguments:**
- `config: ConnectionConfig` - Pool address, port, worker, protocol, duration (validated before creating session)

**Returns:**
- `Ok(String)` - Session ID (UUID) as string for future command reference
- `Err(String)` - Validation error message if config invalid

**Execution Flow:**
```
Frontend                          Backend
│                                 │
├─ User clicks "Start Test" ─────>├─ Receive ConnectionConfig
│                                 ├─ Call config.validate()
│                                 │
│                                 ├─ If invalid:
│                                 │  └─ Return Err("Invalid pool address: ...")
│                                 │
│                                 ├─ If valid:
│                                 │  ├─ Create TestSession
│                                 │  ├─ Generate UUID
│                                 │  ├─ Insert into HashMap
│                                 │  └─ Return Ok(uuid_string)
│                                 │
│<────────── Session ID ──────────┤
│
├─ Store in frontend state
├─ Start polling get_current_metrics
└─ Display dashboard
```

**Example - Frontend (JavaScript):**
```javascript
const config = {
    poolAddress: 'pool.example.com',
    port: 3333,
    worker: 'wallet.worker1',
    password: 'x',
    protocol: 'StratumV1',
    testDurationSecs: 3600
};

try {
    const sessionId = await invoke('start_test', { config });
    console.log('Test started:', sessionId);
    // Store sessionId and begin polling
} catch (error) {
    console.error('Test start failed:', error);
}
```

**Example - Backend (Rust):**
```rust
let config = ConnectionConfig {
    pool_address: "pool.example.com".to_string(),
    port: 3333,
    worker: "wallet.worker1".to_string(),
    password: "x".to_string(),
    protocol: ProtocolVersion::StratumV1,
    test_duration_secs: 3600,
};

// Validate
config.validate()?;  // Returns Err if invalid

// Create session
let session = TestSession::new(config);
let session_id = session.id;

// Store
let mut sessions = state.sessions.lock().await;
sessions.insert(session_id, session);

Ok(session_id.to_string())
```

**Error Handling:**
- `ModelError::InvalidPoolAddress(msg)` → `Err(msg)`
- `ModelError::InvalidPort(port)` → `Err("Invalid port: ...")`
- `ModelError::InvalidWorker(msg)` → `Err(msg)`
- `ModelError::InvalidDuration(msg)` → `Err(msg)`
- `UUID parse error` → `Err(error_msg)`

**Related Commands:**
- [stop_test](#command-stop_test) - Stops running test
- [get_current_metrics](#command-get_current_metrics) - Monitor progress

---

### Command: `stop_test`

**Signature:**
```rust
async fn stop_test(
    session_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String>
```

**Purpose:** Stop a running test. Marks session as Stopped and sets end_time.

**Arguments:**
- `session_id: String` - UUID returned from `start_test`

**Returns:**
- `Ok(())` - Test stopped successfully
- `Err(String)` - Session not found or other error

**Execution Flow:**
```
Frontend                          Backend
│                                 │
├─ User clicks "Stop Test" ──────>├─ Parse session_id UUID
│                                 ├─ Lock sessions HashMap
│                                 │
│                                 ├─ If not found:
│                                 │  └─ Return Err("Session not found")
│                                 │
│                                 ├─ If found:
│                                 │  ├─ session.stop()
│                                 │  │  └─ Sets status=Stopped, end_time=now
│                                 │  └─ Return Ok(())
│                                 │
│<────── Stopped (empty) ─────────┤
│
├─ Stop polling get_current_metrics
├─ Show final report
└─ Enable export buttons
```

**Example - Frontend:**
```javascript
try {
    await invoke('stop_test', { sessionId });
    console.log('Test stopped');
    // Fetch final report
    const report = await invoke('get_report', { sessionId });
} catch (error) {
    console.error('Failed to stop:', error);
}
```

**Error Handling:**
- `UUID parse error` → `Err("error message")`
- `Session not found` → `Err("Session not found")`

**Related Commands:**
- [start_test](#command-start_test) - Starts test
- [get_report](#command-get_report) - Fetch final results

---

### Command: `get_current_metrics`

**Signature:**
```rust
async fn get_current_metrics(
    session_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<CurrentMetrics, String>
```

**Purpose:** Fetch real-time metrics for active test. Called every 1 second by dashboard for live updates.

**Arguments:**
- `session_id: String` - UUID from `start_test`

**Returns:**
- `Ok(CurrentMetrics)` - Current test state with latencies, connection status, elapsed time
- `Err(String)` - Session not found

**CurrentMetrics Structure:**
```rust
pub struct CurrentMetrics {
    pub session_id: String,           // Session UUID
    pub status: SessionStatus,        // Running, Completed, Stopped, Failed
    pub elapsed_secs: u64,            // Seconds elapsed
    pub remaining_secs: Option<u64>,  // Seconds remaining (None if not running)
    pub icmp_current_ms: Option<f64>, // Latest ICMP latency
    pub stratum_current_ms: Option<f64>, // Latest Stratum latency
    pub connection_active: bool,      // Currently connected?
    pub jobs_received: u32,           // Total mining jobs
    pub total_disconnects: u32,       // Total disconnections
}
```

**Execution Flow:**
```
Frontend                          Backend
│                                 │
├─ Poll every 1 second ──────────>├─ Parse session_id UUID
│  (get_current_metrics)          ├─ Lock sessions HashMap
│                                 │
│                                 ├─ If not found:
│                                 │  └─ Return Err("Session not found")
│                                 │
│                                 ├─ If found:
│                                 │  ├─ Call session.get_current_metrics()
│                                 │  │  └─ Returns latest measurement
│                                 │  └─ Return Ok(CurrentMetrics)
│                                 │
│<──── CurrentMetrics JSON ──────┤
│
├─ Update dashboard display
├─ Update latency graph
├─ Update elapsed/remaining timers
├─ Update connection status LED
└─ Count disconnections
```

**Example - Frontend (React):**
```javascript
useEffect(() => {
    const interval = setInterval(async () => {
        try {
            const metrics = await invoke('get_current_metrics', { sessionId });

            // Update UI
            setLatency(metrics.icmpCurrentMs?.toFixed(1) || 'N/A');
            setStratum(metrics.stratumCurrentMs?.toFixed(1) || 'N/A');
            setConnected(metrics.connectionActive);
            setElapsed(metrics.elapsedSecs);
            setRemaining(metrics.remainingSecs);

            // Update graph with new point
            addChartPoint(metrics.icmpCurrentMs, metrics.stratumCurrentMs);

        } catch (error) {
            console.error('Fetch metrics failed:', error);
        }
    }, 1000);  // Poll every 1 second

    return () => clearInterval(interval);
}, [sessionId]);
```

**Error Handling:**
- `UUID parse error` → `Err("error message")`
- `Session not found` → `Err("Session not found")`

**Related Commands:**
- [start_test](#command-start_test) - Required first
- [get_report](#command-get_report) - Call when test completes

---

### Command: `get_report`

**Signature:**
```rust
async fn get_report(
    session_id: String,
    state: tauri::State<'_, AppState>,
) -> Result<TestReport, String>
```

**Purpose:** Generate and retrieve complete test report. Aggregates all measurements and events into final statistics.

**Arguments:**
- `session_id: String` - UUID from `start_test`

**Returns:**
- `Ok(TestReport)` - Complete test results with ratings
- `Err(String)` - Session not found or insufficient data

**TestReport Contains:**
```rust
pub struct TestReport {
    pub session_id: Uuid,
    pub config: ConnectionConfig,
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub icmp_min_ms: f64,
    pub icmp_avg_ms: f64,
    pub icmp_max_ms: f64,
    pub stratum_min_ms: f64,
    pub stratum_avg_ms: f64,
    pub stratum_max_ms: f64,
    pub jitter_ms: f64,
    pub packet_loss_percent: f64,
    pub uptime_percent: f64,
    pub total_jobs_received: u32,
    pub disconnect_stats: DisconnectStats,
    pub network_rating: Rating,
    pub stability_rating: Rating,
    pub overall_rating: Rating,
    pub overall_score: u8,
}
```

**Execution Flow:**
```
Frontend                          Backend
│                                 │
├─ Test completed or user ──────>├─ Parse session_id UUID
│   clicks "View Report"          ├─ Lock sessions HashMap
│                                 │
│                                 ├─ If not found:
│                                 │  └─ Return Err("Session not found")
│                                 │
│                                 ├─ If found:
│                                 │  ├─ Call session.generate_report()
│                                 │  │  ├─ Aggregate ICMP stats
│                                 │  │  ├─ Aggregate Stratum stats
│                                 │  │  ├─ Calculate jitter
│                                 │  │  ├─ Calculate packet loss
│                                 │  │  ├─ Calculate uptime
│                                 │  │  ├─ Analyze disconnects
│                                 │  │  ├─ Apply rating functions
│                                 │  │  └─ Calculate overall score
│                                 │  └─ Return Ok(TestReport)
│                                 │
│<──────── TestReport JSON ──────┤
│
├─ Display report view
├─ Render charts
└─ Enable export buttons
```

**Example - Frontend:**
```javascript
try {
    const report = await invoke('get_report', { sessionId });

    console.log(`Test: ${report.config.poolAddress}:${report.config.port}`);
    console.log(`Duration: ${report.formattedDuration()}`);
    console.log(`ICMP: ${report.icmpAvgMs.toFixed(1)}ms (${report.networkRating})`);
    console.log(`Stratum: ${report.stratumAvgMs.toFixed(1)}ms`);
    console.log(`Jitter: ${report.jitterMs.toFixed(1)}ms`);
    console.log(`Packet Loss: ${report.packetLossPercent.toFixed(2)}%`);
    console.log(`Uptime: ${report.uptimePercent.toFixed(2)}%`);
    console.log(`Disconnects: ${report.disconnectStats.networkErrors} errors`);
    console.log(`Overall: ${report.overallRating} (${report.overallScore}/100)`);

    // Render UI
    renderReportView(report);

} catch (error) {
    console.error('Report fetch failed:', error);
}
```

**Error Handling:**
- `UUID parse error` → `Err("error message")`
- `Session not found` → `Err("Session not found")`
- `InsufficientData` → `Err("Insufficient data for report generation")`

**Related Commands:**
- [stop_test](#command-stop_test) - Typically called before this
- [export_report](#command-export_report) - Export report to file

---

### Command: `export_report`

**Signature:**
```rust
async fn export_report(
    session_id: String,
    format: ExportFormat,
    path: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String>
```

**Purpose:** Export test report to file in specified format (HTML or PDF). PNG export handled by frontend via html2canvas.

**Arguments:**
- `session_id: String` - UUID from `start_test`
- `format: ExportFormat` - `Html`, `Pdf`, or `Png`
- `path: String` - File path to write to

**Returns:**
- `Ok(())` - Export successful
- `Err(String)` - Export failed

**ExportFormat Enum:**
```rust
pub enum ExportFormat {
    Png,   // Via frontend html2canvas
    Pdf,   // Via printpdf library
    Html,  // Direct HTML generation
}
```

**Execution Flow:**
```
Frontend                          Backend
│                                 │
├─ User selects export format     │
├─ Show file save dialog ────────>├─ Parse session_id UUID
│   (let user choose path)        ├─ Lock sessions HashMap
│                                 │
│                                 ├─ If not found:
│                                 │  └─ Return Err("Session not found")
│                                 │
│                                 ├─ If format == PNG:
│                                 │  └─ Return Err("PNG export must use frontend")
│                                 │
│                                 ├─ Generate TestReport
│                                 │
│                                 ├─ If format == HTML:
│                                 │  ├─ Generate HTML from report
│                                 │  └─ Write to path
│                                 │
│                                 ├─ If format == PDF:
│                                 │  ├─ Generate PDF from report
│                                 │  └─ Write to path
│                                 │
│<───────── Ok(()) ──────────────┤
│
├─ Show success message
└─ Open file explorer at path
```

**Example - Frontend (HTML Export):**
```javascript
try {
    const path = 'C:\\Users\\User\\Downloads\\report.html';
    await invoke('export_report', {
        sessionId,
        format: 'Html',
        path
    });
    console.log('Report exported to', path);
} catch (error) {
    console.error('Export failed:', error);
}
```

**Example - Frontend (PNG Export via html2canvas):**
```javascript
import html2canvas from 'html2canvas';

async function exportPng() {
    try {
        const element = document.getElementById('report-view');
        const canvas = await html2canvas(element);
        const link = document.createElement('a');
        link.href = canvas.toDataURL('image/png');
        link.download = 'report.png';
        link.click();
    } catch (error) {
        console.error('PNG export failed:', error);
    }
}
```

**Error Handling:**
- `UUID parse error` → `Err("error message")`
- `Session not found` → `Err("Session not found")`
- `InsufficientData` → `Err("Insufficient data for report generation")`
- `PNG format` → `Err("PNG export must be triggered from frontend")`
- `File write error` → `Err("Failed to write file")`

**Related Commands:**
- [get_report](#command-get_report) - Call first to verify report exists

---

## Communication Protocol

### Message Format

All Tauri commands use JSON serialization:

**Request (Frontend → Backend):**
```json
{
    "cmd": "start_test",
    "args": {
        "config": {
            "poolAddress": "pool.example.com",
            "port": 3333,
            "worker": "wallet.worker1",
            "password": "x",
            "protocol": "StratumV1",
            "testDurationSecs": 3600
        }
    }
}
```

**Success Response (Backend → Frontend):**
```json
{
    "ok": "550e8400-e29b-41d4-a716-446655440000"
}
```

**Error Response:**
```json
{
    "err": "Invalid pool address: Address must be 1-253 characters"
}
```

### Serialization Convention

All field names use `camelCase` in JSON (via `#[serde(rename_all = "camelCase")]`):

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionConfig {
    pub pool_address: String,      // JSON: "poolAddress"
    pub test_duration_secs: u64,   // JSON: "testDurationSecs"
}
```

---

## Error Handling Strategy

### Error Types

All command errors are serialized as `Result<T, String>`:

```rust
pub async fn command(...) -> Result<T, String> {
    operation.map_err(|e| e.to_string())?
}
```

### Common Error Messages

| Error | Cause |
|-------|-------|
| `Invalid pool address: ...` | Pool address validation failed |
| `Invalid port: ...` | Port out of valid range |
| `Invalid worker name: ...` | Worker name too long/short |
| `Invalid duration: ...` | Duration outside 1 min - 24 hours |
| `Session not found` | UUID doesn't match any active session |
| `Insufficient data for report generation` | <1 measurement recorded |

### Frontend Error Handling

```javascript
try {
    const result = await invoke('start_test', { config });
} catch (error) {
    // error is the Err string from backend
    console.error('Command failed:', error);
    showErrorToast(error);
}
```

---

## Concurrency & Thread Safety

### Design Principles

1. **Shared State:** `Arc<Mutex<HashMap<Uuid, TestSession>>>` allows safe concurrent access
2. **Async Operations:** All commands are async and run on Tokio thread pool
3. **Serialized Session Modification:** Mutex ensures only one command modifies a session at a time
4. **Read-Only Copies:** Frontend receives copies of data, never direct references

### Execution Model

```
Tauri Event Loop
├─ Frontend calls start_test
│  └─ Spawned on Tokio pool
│     └─ Lock Mutex
│        ├─ Insert session
│        └─ Unlock Mutex
│
├─ Frontend calls get_current_metrics (concurrent)
│  └─ Spawned on Tokio pool
│     └─ Lock Mutex
│        ├─ Read session data
│        └─ Unlock Mutex
│
└─ Frontend calls get_current_metrics again (concurrent)
   └─ Spawned on Tokio pool
      └─ Lock Mutex
         ├─ Read session data
         └─ Unlock Mutex
```

Multiple commands can run concurrently (e.g., get_current_metrics while processing export), but serialization ensures data consistency.

---

## Related Documentation

- [Core Data Models](../modules/01-core-data-models.md) - Models used in IPC
- [Stratum V1 Client](../modules/10-stratum-v1-client.md) - Protocol implementation (Iteration 2)
- [Report Generation](../modules/30-report-generation.md) - Export functionality (Iteration 6)

---
